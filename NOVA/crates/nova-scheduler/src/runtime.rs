//! Backend-neutral interfaces for a future Android inference adapter.
//! This crate intentionally does not pretend to execute a model yet.

use crate::{Backend, Candidate, Policy, ScheduleError, choose_backend};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub platform: String,
    pub cpu_description: String,
    pub gpu_description: Option<String>,
    pub npu_description: Option<String>,
    pub total_memory_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    pub name: String,
    pub estimated_work_units: u64,
    pub required_memory_bytes: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BackendPlan {
    pub operation_name: String,
    pub selected: Backend,
    pub estimated_cost: f64,
}

/// Capability and cost data must be supplied by a real platform adapter.
pub fn plan_operation(
    operation: &Operation,
    measured_candidates: &[Candidate],
    policy: Policy,
) -> Result<BackendPlan, ScheduleError> {
    let eligible: Vec<Candidate> = measured_candidates
        .iter()
        .filter(|candidate| candidate.available_memory_bytes >= operation.required_memory_bytes)
        .cloned()
        .collect();

    let decision = choose_backend(&eligible, policy)?;
    Ok(BackendPlan {
        operation_name: operation.name.clone(),
        selected: decision.backend,
        estimated_cost: decision.estimated_cost,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_uses_measured_candidate_and_operation_name() {
        let op = Operation {
            name: "attention.qkv".into(),
            estimated_work_units: 1_000,
            required_memory_bytes: 128,
        };
        let candidates = vec![
            Candidate {
                backend: Backend::Cpu,
                supported: true,
                estimated_latency_us: 900,
                estimated_energy_uj: 100,
                memory_required_bytes: 256,
                available_memory_bytes: 4096,
                thermal_risk: 10,
            },
            Candidate {
                backend: Backend::Gpu,
                supported: true,
                estimated_latency_us: 300,
                estimated_energy_uj: 120,
                memory_required_bytes: 256,
                available_memory_bytes: 4096,
                thermal_risk: 10,
            },
        ];
        let plan = plan_operation(&op, &candidates, Policy::default()).unwrap();
        assert_eq!(plan.operation_name, "attention.qkv");
        assert_eq!(plan.selected, Backend::Gpu);
    }
}
