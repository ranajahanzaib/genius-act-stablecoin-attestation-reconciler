use serde::{Deserialize, Serialize};

/// A fixed scale currency amount. `minor` stores ten-thousandths of a unit;
/// no binary floating point is involved in reported-money calculations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Money {
    pub minor: i128,
}

impl Money {
    pub const SCALE: i128 = 10_000;
    pub fn from_minor(minor: i128) -> Self {
        Self { minor }
    }
    pub fn parse_decimal(input: &str) -> Result<Self, &'static str> {
        let (negative, value) = match input.strip_prefix('-') {
            Some(v) => (true, v),
            None => (false, input),
        };
        if value.is_empty() {
            return Err("amount is empty");
        }
        let mut parts = value.split('.');
        let whole = parts.next().ok_or("amount is invalid")?;
        let fraction = parts.next().unwrap_or("");
        if parts.next().is_some()
            || whole.is_empty()
            || !whole.bytes().all(|b| b.is_ascii_digit())
            || !fraction.bytes().all(|b| b.is_ascii_digit())
            || fraction.len() > 4
        {
            return Err("amount must be a decimal with at most four fractional digits");
        }
        let units: i128 = whole.parse().map_err(|_| "amount is out of range")?;
        let padded = format!("{fraction:0<4}");
        let subunits: i128 = padded.parse().map_err(|_| "amount is invalid")?;
        let magnitude = units
            .checked_mul(Self::SCALE)
            .and_then(|n| n.checked_add(subunits))
            .ok_or("amount is out of range")?;
        let minor = if negative {
            magnitude.checked_neg().ok_or("amount is out of range")?
        } else {
            magnitude
        };
        Ok(Self::from_minor(minor))
    }
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.minor.checked_add(rhs.minor).map(Self::from_minor)
    }
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.minor.checked_sub(rhs.minor).map(Self::from_minor)
    }
    pub fn decimal_string(self) -> String {
        let sign = if self.minor < 0 { "-" } else { "" };
        let n = self.minor.unsigned_abs();
        format!(
            "{sign}{}.{:04}",
            n / Self::SCALE as u128,
            n % Self::SCALE as u128
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EvidenceRef {
    pub source_id: String,
    pub url: String,
    pub sha256: Option<String>,
    pub page: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Eligibility {
    Eligible,
    Ineligible,
    Conditional,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReserveLine {
    pub category: String,
    pub amount: Option<Money>,
    pub eligibility: Eligibility,
    pub evidence: Vec<EvidenceRef>,
}

/// A comparison is intentionally unavailable if either amount is unknown.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    pub reserves: Money,
    pub liabilities: Money,
    pub surplus: Money,
    pub shortfall: Money,
}

pub fn reconcile(reserves: Option<Money>, liabilities: Option<Money>) -> Option<Coverage> {
    let (reserves, liabilities) = (reserves?, liabilities?);
    let delta = reserves.checked_sub(liabilities)?;
    Some(Coverage {
        reserves,
        liabilities,
        surplus: Money::from_minor(delta.minor.max(0)),
        shortfall: Money::from_minor(delta.minor.saturating_neg().max(0)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_parity_has_zero_surplus_and_shortfall() {
        let result = reconcile(
            Some(Money::from_minor(10_000)),
            Some(Money::from_minor(10_000)),
        )
        .unwrap();
        assert_eq!(result.surplus, Money::from_minor(0));
        assert_eq!(result.shortfall, Money::from_minor(0));
    }
    #[test]
    fn one_minor_shortfall_is_exact() {
        let result = reconcile(
            Some(Money::from_minor(999_999)),
            Some(Money::from_minor(1_000_000)),
        )
        .unwrap();
        assert_eq!(result.shortfall, Money::from_minor(1));
    }
    #[test]
    fn missing_values_stay_unknown() {
        assert_eq!(reconcile(None, Some(Money::from_minor(2))), None);
    }
    #[test]
    fn surplus_is_not_compliance_and_is_separated() {
        let result = reconcile(Some(Money::from_minor(120)), Some(Money::from_minor(100))).unwrap();
        assert_eq!(result.surplus, Money::from_minor(20));
        assert_eq!(result.shortfall, Money::from_minor(0));
    }
    #[test]
    fn decimal_normalization_is_fixed_scale() {
        assert_eq!(Money::from_minor(-123_456).decimal_string(), "-12.3456");
    }
    #[test]
    fn parses_decimal_exactly_without_float_conversion() {
        assert_eq!(
            Money::parse_decimal("123.4501").unwrap(),
            Money::from_minor(1_234_501)
        );
    }
    #[test]
    fn rejects_excess_precision_and_exponents() {
        assert!(Money::parse_decimal("1.00001").is_err());
        assert!(Money::parse_decimal("1e6").is_err());
    }
}
