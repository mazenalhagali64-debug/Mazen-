//! Small, deterministic scheduling prototype.
//! This does not execute tensors; it selects among backends using supplied measurements.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Cpu,
    Gpu,
    Npu,
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub backend: Backend,
    pub supported: bool,
    pub estimated_latency_us: u64,
    pub estimated_energy_uj: u64,
    pub memory_required_bytes: u64,
    pub available_memory_bytes: u64,
    pub thermal_risk: u8, // 0 (cool) ..= 100 (critical)
}

#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub energy_weight: f64,
    pub memory_weight: f64,
    pub thermal_weight: f64,
    pub max_thermal_risk: u8,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            energy_weight: 0.000_1,
            memory_weight: 0.000_001,
            thermal_weight: 10.0,
            max_thermal_risk: 85,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScheduleError {
    NoCompatibleBackend,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Decision {
    pub backend: Backend,
    pub estimated_cost: f64,
}

/// Select the lowest-cost compatible backend.
/// Estimates must come from real device measurements; this function makes no hardware assumptions.
pub fn choose_backend(
    candidates: &[Candidate],
    policy: Policy,
) -> Result<Decision, ScheduleError> {
    candidates
        .iter()
        .filter(|c| {
            c.supported
                && c.memory_required_bytes <= c.available_memory_bytes
                && c.thermal_risk <= policy.max_thermal_risk
        })
        .map(|c| {
            let memory_pressure = if c.available_memory_bytes == 0 {
                f64::INFINITY
            } else {
                c.memory_required_bytes as f64 / c.available_memory_bytes as f64
            };
            let cost = c.estimated_latency_us as f64
                + policy.energy_weight * c.estimated_energy_uj as f64
                + policy.memory_weight * memory_pressure
                + policy.thermal_weight * c.thermal_risk as f64;
            Decision { backend: c.backend, estimated_cost: cost }
        })
        .min_by(|a, b| a.estimated_cost.total_cmp(&b.estimated_cost))
        .ok_or(ScheduleError::NoCompatibleBackend)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(backend: Backend, latency: u64, supported: bool) -> Candidate {
        Candidate {
            backend,
            supported,
            estimated_latency_us: latency,
            estimated_energy_uj: 100,
            memory_required_bytes: 100,
            available_memory_bytes: 1_000,
            thermal_risk: 10,
        }
    }

    #[test]
    fn selects_fastest_when_costs_are_equal() {
        let options = [
            candidate(Backend::Cpu, 900, true),
            candidate(Backend::Gpu, 300, true),
        ];
        let result = choose_backend(&options, Policy::default()).unwrap();
        assert_eq!(result.backend, Backend::Gpu);
    }

    #[test]
    fn ignores_unsupported_backend() {
        let options = [
            candidate(Backend::Npu, 10, false),
            candidate(Backend::Cpu, 500, true),
        ];
        let result = choose_backend(&options, Policy::default()).unwrap();
        assert_eq!(result.backend, Backend::Cpu);
    }

    #[test]
    fn rejects_backend_that_exceeds_memory_budget() {
        let mut cpu = candidate(Backend::Cpu, 10, true);
        cpu.memory_required_bytes = 2_000;
        let result = choose_backend(&[cpu], Policy::default());
        assert_eq!(result, Err(ScheduleError::NoCompatibleBackend));
    }

    #[test]
    fn rejects_thermally_unsafe_backend() {
        let mut gpu = candidate(Backend::Gpu, 10, true);
        gpu.thermal_risk = 99;
        let result = choose_backend(&[gpu], Policy::default());
        assert_eq!(result, Err(ScheduleError::NoCompatibleBackend));
    }
}
