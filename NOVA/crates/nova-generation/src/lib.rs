//! Bounded vocabulary-logit projection and token-selection primitives.
//! This crate does not own a tokenizer, model loader, RNG, or generation loop.

use nova_ops::{linear, OpError};
use nova_tensor::{TensorF32, TensorLimits};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum GenerationError {
    EmptyLogits,
    NonFiniteLogit,
    InvalidTopK,
    InvalidTemperature,
    InvalidRandomSample,
    Operation(OpError),
}
impl From<OpError> for GenerationError {
    fn from(value: OpError) -> Self { Self::Operation(value) }
}
impl fmt::Display for GenerationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for GenerationError {}

/// Projects a final hidden vector to vocabulary logits using [vocabulary, hidden] weights.
pub fn project_logits(
    hidden: &TensorF32,
    output_weights: &TensorF32,
    output_bias: Option<&TensorF32>,
    limits: TensorLimits,
) -> Result<TensorF32, GenerationError> {
    if hidden.rank() != 1 || output_weights.rank() != 2
        || output_weights.shape()[1] != hidden.shape()[0]
    {
        return Err(GenerationError::Operation(OpError::ShapeMismatch));
    }
    let logits = linear(hidden, output_weights, output_bias, limits)?;
    if logits.as_slice().is_empty() {
        return Err(GenerationError::EmptyLogits);
    }
    if logits.as_slice().iter().any(|value| !value.is_finite()) {
        return Err(GenerationError::NonFiniteLogit);
    }
    Ok(logits)
}

/// Selects the highest-logit token. Ties resolve to the lowest token index.
pub fn greedy_token(logits: &TensorF32) -> Result<usize, GenerationError> {
    validate_logits(logits)?;
    let mut best_index = 0;
    for (index, &value) in logits.as_slice().iter().enumerate().skip(1) {
        if value > logits.as_slice()[best_index] {
            best_index = index;
        }
    }
    Ok(best_index)
}

/// Samples from the top-k logits using a caller-provided uniform value in [0, 1).
/// Supplying randomness from the caller keeps RNG policy and reproducibility outside the engine.
pub fn sample_top_k(
    logits: &TensorF32,
    top_k: usize,
    temperature: f32,
    uniform_sample: f64,
) -> Result<usize, GenerationError> {
    validate_logits(logits)?;
    if top_k == 0 { return Err(GenerationError::InvalidTopK); }
    if !temperature.is_finite() || temperature <= 0.0 {
        return Err(GenerationError::InvalidTemperature);
    }
    if !uniform_sample.is_finite() || !(0.0..1.0).contains(&uniform_sample) {
        return Err(GenerationError::InvalidRandomSample);
    }

    let values = logits.as_slice();
    let mut candidates: Vec<usize> = (0..values.len()).collect();
    candidates.sort_unstable_by(|&a, &b| values[b].total_cmp(&values[a]).then_with(|| a.cmp(&b)));
    candidates.truncate(top_k.min(candidates.len()));

    let max_logit = values[candidates[0]];
    let mut weights = Vec::new();
    weights.try_reserve_exact(candidates.len())
        .map_err(|_| GenerationError::Operation(OpError::AllocationFailed))?;
    let mut total = 0.0f64;
    for &index in &candidates {
        let weight = (((values[index] - max_logit) / temperature) as f64).exp();
        total += weight;
        weights.push(weight);
    }

    let threshold = uniform_sample * total;
    let mut cumulative = 0.0f64;
    for (&index, weight) in candidates.iter().zip(weights.iter()) {
        cumulative += weight;
        if threshold < cumulative { return Ok(index); }
    }
    Ok(*candidates.last().expect("top-k candidates cannot be empty"))
}

fn validate_logits(logits: &TensorF32) -> Result<(), GenerationError> {
    if logits.rank() != 1 || logits.as_slice().is_empty() {
        return Err(GenerationError::EmptyLogits);
    }
    if logits.as_slice().iter().any(|value| !value.is_finite()) {
        return Err(GenerationError::NonFiniteLogit);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> TensorLimits { TensorLimits { max_elements: 128, max_bytes: 512 } }

    #[test]
    fn projects_hidden_state_to_vocabulary_logits() {
        let hidden = TensorF32::from_vec(&[2], vec![2.0, 1.0], limits()).unwrap();
        let weights = TensorF32::from_vec(&[3, 2], vec![1., 0., 0., 2., 1., 1.], limits()).unwrap();
        let logits = project_logits(&hidden, &weights, None, limits()).unwrap();
        assert_eq!(logits.as_slice(), &[2., 2., 3.]);
    }

    #[test]
    fn greedy_selection_uses_first_index_for_ties() {
        let logits = TensorF32::from_vec(&[4], vec![1., 4., 4., 2.], limits()).unwrap();
        assert_eq!(greedy_token(&logits).unwrap(), 1);
    }

    #[test]
    fn top_k_sampling_never_selects_outside_candidate_set() {
        let logits = TensorF32::from_vec(&[4], vec![1., 4., 3., 2.], limits()).unwrap();
        assert_eq!(sample_top_k(&logits, 2, 1.0, 0.999).unwrap(), 2);
    }

    #[test]
    fn validates_sampling_parameters_and_logits() {
        let logits = TensorF32::from_vec(&[2], vec![1., 2.], limits()).unwrap();
        assert_eq!(sample_top_k(&logits, 0, 1.0, 0.5), Err(GenerationError::InvalidTopK));
        assert_eq!(sample_top_k(&logits, 2, 0.0, 0.5), Err(GenerationError::InvalidTemperature));
        assert_eq!(sample_top_k(&logits, 2, 1.0, 1.0), Err(GenerationError::InvalidRandomSample));
        let bad = TensorF32::from_vec(&[2], vec![f32::NAN, 1.], limits()).unwrap();
        assert_eq!(greedy_token(&bad), Err(GenerationError::NonFiniteLogit));
    }
}
