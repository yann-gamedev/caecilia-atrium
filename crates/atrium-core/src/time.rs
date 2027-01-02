//! Tanggal bisnis lokal dan instant UTC (`docs/structure.md` §3).

use std::fmt;

use jiff::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Teks bukan tanggal kalender `YYYY-MM-DD` yang ada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Tanggal tidak valid.")]
pub struct InvalidDate;

/// Teks bukan instant RFC 3339.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Waktu tidak valid.")]
pub struct InvalidInstant;

/// Tanggal kalender lokal tanpa jam dan zona waktu, misalnya tanggal transaksi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BusinessDate(Date);

impl BusinessDate {
    /// Terima hanya `YYYY-MM-DD`. Parser `jiff` juga menerima bentuk lain, misalnya `20260228`.
    pub fn parse(value: &str) -> Result<Self, InvalidDate> {
        let date: Date = value.parse().map_err(|_| InvalidDate)?;
        // Panjang 10 menolak tahun enam digit bertanda yang juga dikenal `jiff`.
        if value.len() == 10 && date.to_string() == value {
            Ok(Self(date))
        } else {
            Err(InvalidDate)
        }
    }

    /// Nilai `jiff` untuk hitungan kalender.
    pub fn date(self) -> Date {
        self.0
    }
}

impl From<Date> for BusinessDate {
    fn from(date: Date) -> Self {
        Self(date)
    }
}

impl TryFrom<String> for BusinessDate {
    type Error = InvalidDate;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<BusinessDate> for String {
    fn from(date: BusinessDate) -> Self {
        date.to_string()
    }
}

impl fmt::Display for BusinessDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Titik waktu UTC berpresisi detik.
///
/// Teksnya selalu `YYYY-MM-DDTHH:MM:SSZ`, sehingga urutan teks di database sama dengan urutan waktu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Instant(Timestamp);

impl Instant {
    pub fn now() -> Self {
        Timestamp::now().into()
    }

    /// Terima RFC 3339 dengan offset apa pun, lalu simpan sebagai UTC.
    pub fn parse(value: &str) -> Result<Self, InvalidInstant> {
        value
            .parse::<Timestamp>()
            .map(Self::from)
            .map_err(|_| InvalidInstant)
    }

    /// Nilai `jiff` untuk hitungan waktu.
    pub fn timestamp(self) -> Timestamp {
        self.0
    }
}

impl From<Timestamp> for Instant {
    fn from(timestamp: Timestamp) -> Self {
        // Detik dari `Timestamp` yang sah selalu sah, jadi cadangannya tidak pernah terpakai.
        Self(Timestamp::from_second(timestamp.as_second()).unwrap_or(timestamp))
    }
}

impl TryFrom<String> for Instant {
    type Error = InvalidInstant;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<Instant> for String {
    fn from(instant: Instant) -> Self {
        instant.to_string()
    }
}

impl fmt::Display for Instant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_value, json, to_value};

    #[test]
    fn business_date_keeps_its_text_form() {
        for valid in ["2026-02-28", "2028-02-29", "2026-12-31"] {
            assert_eq!(BusinessDate::parse(valid).unwrap().to_string(), valid);
        }
    }

    #[test]
    fn business_date_rejects_missing_days_and_other_formats() {
        for invalid in [
            "2026-02-30",
            "2026-02-29",
            "2026-13-01",
            "20260228",
            "2026-2-28",
            "28-02-2026",
            "-000001-02-28",
            "2026-02-28T10:00:00",
            " 2026-02-28",
            "",
        ] {
            assert_eq!(
                BusinessDate::parse(invalid),
                Err(InvalidDate),
                "{invalid:?}"
            );
        }
    }

    #[test]
    fn business_date_is_checked_when_deserialized() {
        let date: BusinessDate = from_value(json!("2026-02-28")).unwrap();
        assert_eq!(to_value(date).unwrap(), json!("2026-02-28"));
        assert!(from_value::<BusinessDate>(json!("2026-02-30")).is_err());
    }

    #[test]
    fn instant_is_normalized_to_utc_seconds() {
        for (input, expected) in [
            ("2026-12-07T10:00:00Z", "2026-12-07T10:00:00Z"),
            ("2026-12-07T17:00:00+07:00", "2026-12-07T10:00:00Z"),
            ("2026-12-07T10:00:00.987Z", "2026-12-07T10:00:00Z"),
        ] {
            assert_eq!(Instant::parse(input).unwrap().to_string(), expected);
        }
    }

    #[test]
    fn instant_needs_a_date_time_and_offset() {
        for invalid in [
            "2026-12-07",
            "2026-12-07T10:00:00",
            "2026-02-30T10:00:00Z",
            "",
        ] {
            assert_eq!(Instant::parse(invalid), Err(InvalidInstant), "{invalid:?}");
        }
    }

    #[test]
    fn current_instant_round_trips_through_json() {
        let now = Instant::now();
        assert_eq!(from_value::<Instant>(to_value(now).unwrap()).unwrap(), now);
    }
}
