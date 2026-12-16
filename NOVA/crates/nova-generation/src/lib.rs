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
    Transformer(nova_transformer::TransformerBlockError),
    Tensor(nova_tensor::TensorError),
}
impl From<OpError> for GenerationError {
    fn from(value: OpError) -> Self { Self::Operation(value) }
}
impl From<nova_transformer::TransformerBlockError> for GenerationError {
    fn from(value: nova_transformer::TransformerBlockError) -> Self { Self::Transformer(value) }
}
impl From<nova_tensor::TensorError> for GenerationError {
    fn from(value: nova_tensor::TensorError) -> Self { Self::Tensor(value) }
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

/// Output of one bounded greedy generation request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationOutput {
    /// Newly selected token IDs. Includes the EOS token if one was selected.
    pub generated_token_ids: Vec<usize>,
    /// Absolute position at which the next token would be evaluated.
    pub next_position: usize,
    /// True when generation stopped because the selected token matched EOS.
    pub stopped_on_eos: bool,
}

/// Run a complete token-ID-to-token-ID greedy decode using caller-owned model data.
///
/// embedding_table is [vocabulary, hidden], final_norm is the final RMSNorm
/// scale, and output_weights is [vocabulary, hidden]. Each layer owns its
/// immutable weights; caches[i] belongs to layers[i].
///
/// This function does not tokenize text, load weights, create KV caches, or own
/// an RNG. It is a bounded F32 CPU reference loop intended for correctness tests.
pub fn generate_greedy(
    prompt_token_ids: &[usize],
    max_new_tokens: usize,
    eos_token_id: Option<usize>,
    embedding_table: &TensorF32,
    layers: &[nova_transformer::TransformerLayer<'_>],
    caches: &mut [nova_attention::KVCache],
    final_norm: &TensorF32,
    output_weights: &TensorF32,
    output_bias: Option<&TensorF32>,
    position_start: usize,
    rotary_dim: usize,
    rope_theta: f32,
    rms_epsilon: f32,
    limits: TensorLimits,
) -> Result<GenerationOutput, GenerationError> {
    use nova_ops::{embedding, rms_norm};

    if prompt_token_ids.is_empty() {
        return Err(GenerationError::Operation(OpError::ShapeMismatch));
    }
    if layers.is_empty() {
        return Err(GenerationError::Transformer(
            nova_transformer::TransformerBlockError::EmptyModel,
        ));
    }
    if layers.len() != caches.len() {
        return Err(GenerationError::Transformer(
            nova_transformer::TransformerBlockError::LayerCacheCountMismatch {
                layers: layers.len(),
                caches: caches.len(),
            },
        ));
    }
    if embedding_table.rank() != 2 || output_weights.rank() != 2
        || final_norm.rank() != 1
        || embedding_table.shape()[1] != final_norm.shape()[0]
        || output_weights.shape()[1] != final_norm.shape()[0]
        || embedding_table.shape()[0] != output_weights.shape()[0]
    {
        return Err(GenerationError::Operation(OpError::ShapeMismatch));
    }
    if let Some(eos) = eos_token_id {
        if eos >= embedding_table.shape()[0] {
            return Err(GenerationError::Operation(OpError::ShapeMismatch));
        }
    }

    // Validate the full position range before the first cache mutation.
    let total_positions = prompt_token_ids.len().checked_add(max_new_tokens)
        .ok_or(GenerationError::Transformer(
            nova_transformer::TransformerBlockError::PositionOverflow
        ))?;
    if total_positions > 0 {
        position_start.checked_add(total_positions - 1)
            .ok_or(GenerationError::Transformer(
                nova_transformer::TransformerBlockError::PositionOverflow
            ))?;
    }

    let mut hidden: Option<TensorF32> = None;
    for (offset, &token_id) in prompt_token_ids.iter().enumerate() {
        let token_embedding = embedding(embedding_table, token_id, limits)?;
        hidden = Some(nova_transformer::run_transformer_layers(
            &token_embedding, layers, caches, position_start + offset,
            rotary_dim, rope_theta, rms_epsilon, limits,
        )?);
    }

    let mut current_hidden = hidden.expect("non-empty prompt was validated");
    let mut generated = Vec::new();
    generated.try_reserve_exact(max_new_tokens)
        .map_err(|_| GenerationError::Operation(OpError::AllocationFailed))?;
    let mut stopped_on_eos = false;

    for step in 0..max_new_tokens {
        let normalized = rms_norm(&current_hidden, final_norm, rms_epsilon, limits)?;
        let logits = project_logits(&normalized, output_weights, output_bias, limits)?;
        let next_token = greedy_token(&logits)?;
        generated.push(next_token);

        if eos_token_id == Some(next_token) {
            stopped_on_eos = true;
            break;
        }

        // Process the selected token so its KV entry is ready for the next step.
        let next_embedding = embedding(embedding_table, next_token, limits)?;
        current_hidden = nova_transformer::run_transformer_layers(
            &next_embedding, layers, caches,
            position_start + prompt_token_ids.len() + step,
            rotary_dim, rope_theta, rms_epsilon, limits,
        )?;
    }

    let next_position = position_start + prompt_token_ids.len() + generated.len();
    Ok(GenerationOutput {
        generated_token_ids: generated,
        next_position,
        stopped_on_eos,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> TensorLimits { TensorLimits { max_elements: 128, max_bytes: 512 } }

    #[test]
    fn greedy_generation_runs_prompt_and_autoregressive_tokens() {
        use nova_transformer::{GqaLayout, TransformerBlockWeights, TransformerLayer};
        use nova_attention::KVCache;

        let limits = limits();
        let identity = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits).unwrap();
        let scale = TensorF32::from_vec(&[2], vec![1., 1.], limits).unwrap();
        let weights = TransformerBlockWeights {
            attention_norm: &scale,
            query: &identity,
            key: &identity,
            value: &identity,
            attention_output: &identity,
            feed_forward_norm: &scale,
            feed_forward_gate: &identity,
            feed_forward_up: &identity,
            feed_forward_down: &identity,
        };
        let layers = [TransformerLayer {
            weights,
            layout: GqaLayout::new(1, 1, 2).unwrap(),
        }];
        let embeddings = TensorF32::from_vec(
            &[3, 2], vec![1., 0., 0.5, 0.5, 0., 1.], limits,
        ).unwrap();
        let final_norm = TensorF32::from_vec(&[2], vec![1., 1.], limits).unwrap();
        let output = TensorF32::from_vec(
            &[3, 2], vec![0., 0., 10., 0., 0., 0.], limits,
        ).unwrap();
        let mut caches = [KVCache::new(1, 2, 8, 8 * 1 * 2 * 4 * 2).unwrap()];

        let result = generate_greedy(
            &[0], 2, None, &embeddings, &layers, &mut caches,
            &final_norm, &output, None, 0, 2, 10_000., 1e-5, limits,
        ).unwrap();

        assert_eq!(result.generated_token_ids, vec![1, 1]);
        assert!(!result.stopped_on_eos);
        assert_eq!(result.next_position, 3);
        assert_eq!(caches[0].len(), 3);
    }

    #[test]
    fn greedy_generation_stops_on_eos_token() {
        use nova_transformer::{GqaLayout, TransformerBlockWeights, TransformerLayer};
        use nova_attention::KVCache;

        let limits = limits();
        let identity = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits).unwrap();
        let scale = TensorF32::from_vec(&[2], vec![1., 1.], limits).unwrap();
        let layers = [TransformerLayer {
            weights: TransformerBlockWeights {
                attention_norm: &scale, query: &identity, key: &identity,
                value: &identity, attention_output: &identity,
                feed_forward_norm: &scale, feed_forward_gate: &identity,
                feed_forward_up: &identity, feed_forward_down: &identity,
            },
            layout: GqaLayout::new(1, 1, 2).unwrap(),
        }];
        let embeddings = TensorF32::from_vec(
            &[3, 2], vec![1., 0., 0.5, 0.5, 0., 1.], limits,
        ).unwrap();
        let final_norm = TensorF32::from_vec(&[2], vec![1., 1.], limits).unwrap();
        let output = TensorF32::from_vec(
            &[3, 2], vec![0., 0., 10., 0., 0., 0.], limits,
        ).unwrap();
        let mut caches = [KVCache::new(1, 2, 8, 128).unwrap()];

        let result = generate_greedy(
            &[0], 5, Some(1), &embeddings, &layers, &mut caches,
            &final_norm, &output, None, 0, 2, 10_000., 1e-5, limits,
        ).unwrap();

        assert_eq!(result.generated_token_ids, vec![1]);
        assert!(result.stopped_on_eos);
        assert_eq!(caches[0].len(), 1);
    }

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
