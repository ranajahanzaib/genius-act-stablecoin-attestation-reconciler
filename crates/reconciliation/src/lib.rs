use reserveledger_domain::{Money, reconcile};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResultState {
    NotEvaluated {
        reason: String,
    },
    Evaluated {
        coverage: reserveledger_domain::Coverage,
    },
}

pub fn reported_reserve_coverage(
    reserves: Option<Money>,
    liabilities: Option<Money>,
) -> ResultState {
    match reconcile(reserves, liabilities) {
        Some(coverage) => ResultState::Evaluated { coverage },
        None => ResultState::NotEvaluated {
            reason: "Both dated, scope-matched reserve and liability amounts are required.".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_to_treat_unavailable_evidence_as_zero() {
        assert!(matches!(
            reported_reserve_coverage(Some(Money::from_minor(0)), None),
            ResultState::NotEvaluated { .. }
        ));
    }
}
