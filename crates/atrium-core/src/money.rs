//! Uang sebagai bilangan bulat minor unit, tanpa floating point (AGENTS.md aturan 3).

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Hasil hitungan uang berada di luar rentang `i64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Nominal terlalu besar.")]
pub struct AmountOverflow;

/// Kode mata uang bukan tiga huruf A–Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Kode mata uang harus tiga huruf kapital.")]
pub struct InvalidCurrencyCode;

/// Nominal dalam satuan terkecil mata uangnya (IDR: rupiah, USD: sen). Boleh negatif.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct MinorAmount(pub i64);

impl MinorAmount {
    /// Jumlahkan dua nominal dari mata uang yang sama.
    pub fn checked_add(self, other: Self) -> Result<Self, AmountOverflow> {
        self.0.checked_add(other.0).map(Self).ok_or(AmountOverflow)
    }

    /// Kurangkan nominal lain dari mata uang yang sama.
    pub fn checked_sub(self, other: Self) -> Result<Self, AmountOverflow> {
        self.0.checked_sub(other.0).map(Self).ok_or(AmountOverflow)
    }
}

/// Kode mata uang ISO 4217 yang bentuknya sudah diperiksa.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CurrencyCode(String);

impl CurrencyCode {
    /// Terima tepat tiga huruf A–Z. Huruf kecil ditolak, tidak diubah diam-diam.
    pub fn parse(value: &str) -> Result<Self, InvalidCurrencyCode> {
        if value.len() == 3 && value.bytes().all(|byte| byte.is_ascii_uppercase()) {
            Ok(Self(value.to_owned()))
        } else {
            Err(InvalidCurrencyCode)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for CurrencyCode {
    type Error = InvalidCurrencyCode;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<CurrencyCode> for String {
    fn from(code: CurrencyCode) -> Self {
        code.0
    }
}

impl fmt::Display for CurrencyCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_value, json, to_value};

    #[test]
    fn adds_and_subtracts_minor_units() {
        let (a, b) = (MinorAmount(1_250_000), MinorAmount(2_000_000));
        assert_eq!(a.checked_add(b), Ok(MinorAmount(3_250_000)));
        assert_eq!(a.checked_sub(b), Ok(MinorAmount(-750_000)));
    }

    #[test]
    fn overflow_is_an_error() {
        let (max, min, one) = (MinorAmount(i64::MAX), MinorAmount(i64::MIN), MinorAmount(1));
        assert_eq!(max.checked_add(one), Err(AmountOverflow));
        assert_eq!(min.checked_sub(one), Err(AmountOverflow));
    }

    #[test]
    fn amount_is_a_plain_integer_in_json() {
        assert_eq!(to_value(MinorAmount(-1250)).unwrap(), json!(-1250));
        assert_eq!(
            from_value::<MinorAmount>(json!(1250)).unwrap(),
            MinorAmount(1250)
        );
        assert!(from_value::<MinorAmount>(json!(12.5)).is_err());
        assert!(from_value::<MinorAmount>(json!("1250")).is_err());
    }

    #[test]
    fn currency_code_needs_three_capital_letters() {
        assert_eq!(CurrencyCode::parse("IDR").unwrap().as_str(), "IDR");
        for invalid in ["idr", "Idr", "ID", "IDRR", "", "ID1", " IDR", "ÄÖÜ"] {
            assert_eq!(
                CurrencyCode::parse(invalid),
                Err(InvalidCurrencyCode),
                "{invalid:?}"
            );
        }
    }

    #[test]
    fn currency_code_is_checked_when_deserialized() {
        let code: CurrencyCode = from_value(json!("USD")).unwrap();
        assert_eq!(to_value(code).unwrap(), json!("USD"));
        assert!(from_value::<CurrencyCode>(json!("usd")).is_err());
    }
}
