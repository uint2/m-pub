use super::Date;

use chrono::{DateTime, Utc};

use core::fmt;

impl From<DateTime<Utc>> for Date {
    fn from(value: DateTime<Utc>) -> Self {
        Self(value)
    }
}

impl From<&str> for Date {
    fn from(value: &str) -> Self {
        Self::parse_yyyy_mm_dd(value)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl PartialEq for Date {
    fn eq(&self, other: &Self) -> bool {
        self.0.date_naive() == other.0.date_naive()
    }
}

#[allow(unused)]
pub mod no_delim {
    use super::*;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(date: &Date, se: S) -> Result<S::Ok, S::Error> {
        se.serialize_str(date.to_yyyy_mm_dd_no_delim().as_str())
    }

    /// Deseralizes "YYYYMMDD" to `Date`. No delimiters.
    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Date, D::Error> {
        let value = <&str>::deserialize(de)?;
        Ok(Date::parse_yyyy_mm_dd_no_delim(&value))
    }
}

#[allow(unused)]
pub mod with_delim {
    use super::*;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(date: &Date, se: S) -> Result<S::Ok, S::Error> {
        se.serialize_str(date.to_yyyy_mm_dd().as_str())
    }

    /// Deseralizes "YYYYMMDD" to `Date`. No delimiters.
    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Date, D::Error> {
        let value = <&str>::deserialize(de)?;
        Ok(Date::parse_yyyy_mm_dd(&value))
    }
}
