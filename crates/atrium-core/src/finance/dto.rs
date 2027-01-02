//! DTO keuangan; bentuknya sama dengan `docs/ipc-commands.md` §3.

use serde::Serialize;

use crate::money::CurrencyCode;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyDTO {
    pub currency_code: CurrencyCode,
    /// Jumlah digit desimal mata uang (IDR: 0, USD: 2).
    pub minor_unit_exponent: u8,
    pub display_name: String,
    pub is_active: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, to_value};

    #[test]
    fn currency_matches_the_ipc_contract() {
        let currency = CurrencyDTO {
            currency_code: CurrencyCode::parse("USD").unwrap(),
            minor_unit_exponent: 2,
            display_name: "US Dollar".to_owned(),
            is_active: true,
        };
        assert_eq!(
            to_value(currency).unwrap(),
            json!({
                "currencyCode": "USD",
                "minorUnitExponent": 2,
                "displayName": "US Dollar",
                "isActive": true,
            })
        );
    }
}
