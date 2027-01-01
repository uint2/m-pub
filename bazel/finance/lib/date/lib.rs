mod impls;
mod ops;
mod traits;

pub use traits::*;

#[allow(unused)]
pub use impls::{no_delim, with_delim};

use chrono::{DateTime, Datelike, Months, TimeDelta, Timelike, Utc};

use core::ops::Range;

/// A date. Equality is based on day (UTC timezone) only. When made into a
/// `Range<Date>`, it becomes an iterator that yields the end-of-months between
/// the two dates.
#[derive(Clone, Copy, Eq, PartialOrd, Ord)]
pub struct Date(DateTime<Utc>);

pub struct DateMonthIter {
    day_of_month: DayOfMonth,
    range: Range<Date>,
}

impl Iterator for DateMonthIter {
    type Item = Date;
    fn next(&mut self) -> Option<Self::Item> {
        let start = self.range.start;
        let item = self.day_of_month.of(start);
        // The iteration is done.
        if item >= self.range.end {
            return None;
        }
        let is_after_start = start <= item;
        self.range.start += Months::new(1);
        if is_after_start { Some(item) } else { self.next() }
    }
}

#[allow(unused)]
#[derive(Clone, Copy)]
pub enum DayOfMonth {
    // First day of the month.
    First,
    // Last day of the month.
    Last,
}

impl DayOfMonth {
    pub fn of(&self, mut date: Date) -> Date {
        match self {
            DayOfMonth::First => {
                date.0 = date.0.with_day(1).unwrap();
                date.0 = date.0.with_hour(0).unwrap();
                date.0 = date.0.with_minute(0).unwrap();
                date.0 = date.0.with_second(0).unwrap();
            }
            DayOfMonth::Last => {
                date.0 = date.0.with_day(date.0.num_days_in_month() as u32).unwrap();
                date.0 = date.0.with_hour(23).unwrap();
                date.0 = date.0.with_minute(59).unwrap();
                date.0 = date.0.with_second(59).unwrap();
            }
        }
        date
    }
}

#[allow(unused)]
impl Date {
    /// A faraway date. To whoever's who's living there (or then), heyy.
    pub fn far() -> Self {
        Date::parse_yyyy_mm_dd("7000-12-25")
    }

    pub const fn from_datetime(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }

    pub const fn timestamp(&self) -> i64 {
        self.0.timestamp()
    }

    pub fn next_month(&self, day: DayOfMonth) -> Self {
        let mut d = self.0 + Months::new(1);
        let day = match day {
            DayOfMonth::First => 1,
            DayOfMonth::Last => d.num_days_in_month(),
        };
        Self(d.with_day(day as u32).unwrap())
    }

    pub fn from_year_month(year: i64, month: i64, day: DayOfMonth) -> Self {
        use chrono::format::Parsed;

        let mut parsed = Parsed::new();
        parsed.set_year(year);
        parsed.set_month(month);
        parsed.set_day(1);
        parsed.set_hour(0);
        parsed.set_minute(0);
        parsed.set_second(0);
        parsed.set_offset(0);
        let mut date = Self(parsed.to_datetime().unwrap().to_utc());
        day.of(date)
    }

    /// Checks if a date is within the range another date.
    pub fn is_within(&self, other: &Self, delta: TimeDelta) -> bool {
        (self.0 - other.0).abs() <= delta.abs()
    }

    /// Parses a YYYY-MM-DD. With any one-byte delimiter. Uses UTC timezone.
    pub fn parse_yyyy_mm_dd(value: &str) -> Self {
        let mut buf = *b"xxxx-xx-xxT00:00:00-00:00";
        let value = value.as_bytes();
        buf[0..4].copy_from_slice(&value[0..4]);
        buf[5..7].copy_from_slice(&value[5..7]);
        buf[8..10].copy_from_slice(&value[8..10]);
        let buf = core::str::from_utf8(&buf).unwrap();
        Self(DateTime::parse_from_rfc3339(buf).unwrap().to_utc())
    }

    /// Parses a YYYY-MM-DD. With no delimiter. Uses UTC timezone.
    pub fn parse_yyyy_mm_dd_no_delim(value: &str) -> Self {
        let y = &value[0..4];
        let m = &value[4..6];
        let d = &value[6..8];
        Self::parse_yyyy_mm_dd(&format!("{y}-{m}-{d}"))
    }

    // Returns the year number in the calendar date.
    pub fn year(&self) -> i32 {
        self.0.year()
    }

    /// Returns the month number starting from 1.
    /// The return value ranges from 1 to 12.
    pub fn month(&self) -> u32 {
        self.0.month()
    }

    /// Returns the day of month starting from 1.
    /// The return value ranges from 1 to 31. (The last day of month differs by months.)
    pub fn day(&self) -> u32 {
        self.0.day()
    }

    /// Make a "YYYY-MM-DD" format string. Suitable for ISO format.
    pub fn to_yyyy_mm_dd(&self) -> String {
        let mut text = self.0.to_rfc3339();
        text.truncate(10);
        text
    }

    /// Make a "YYYYMMDD" format string.
    pub fn to_yyyy_mm_dd_no_delim(&self) -> String {
        let text = self.to_yyyy_mm_dd();
        let year = &text[0..4];
        let month = &text[5..7];
        let day = &text[8..10];
        format!("{}{}{}", year, month, day)
    }

    /// Converts to a `chrono::DateTime`, using Singapore timezone.
    pub fn to_datetime_sg(&self) -> DateTime<chrono_tz::Tz> {
        self.0.with_timezone(&chrono_tz::Singapore)
    }

    /// Converts to a `chrono::DateTime` in the purest way.
    pub fn to_datetime(&self) -> DateTime<Utc> {
        self.0
    }

    /// Get today's date.
    pub fn today() -> Self {
        Self::from(Utc::now())
    }

    /// Converts date to an `f64` value for ZDATE in Money Manager. Uses
    /// Singapore timezone.
    pub fn to_money_manager_zdate(&self) -> f64 {
        let zdate = self.0.timestamp() - ZDATE_SECONDS_DELTA;
        // Pertube it so that SQLite is convinced it's a floating point value,
        // and not an integer.
        zdate as f64 + 0.1
    }

    /// Gets a date from an `f64` value for ZDATE in Money Manager. Uses
    /// Singapore timezone.
    pub fn from_money_manager_zdate(zdate: f64) -> Self {
        let date =
            DateTime::from_timestamp(zdate as i64 + ZDATE_SECONDS_DELTA, 0).unwrap();
        Self(date)
    }

    pub const fn from_timestamp_secs(secs: i64) -> Option<Self> {
        let Some(dt) = DateTime::from_timestamp_secs(secs) else { return None };
        Some(Self(dt))
    }

    /// Returns an RFC 3339 and ISO 8601 date and time string such as `1996-12-19T16:39:57-08:00`.
    pub fn to_rfc3339(&self) -> String {
        self.0.to_rfc3339()
    }

    pub const fn month_range(&self, end: Self, day: DayOfMonth) -> DateMonthIter {
        DateMonthIter { day_of_month: day, range: *self..end }
    }
}

#[test]
fn end_of_month() {
    assert_eq!(
        Date::from_year_month(2026, 02, DayOfMonth::Last).to_yyyy_mm_dd(),
        "2026-02-28"
    );
    assert_eq!(
        Date::from_year_month(2026, 03, DayOfMonth::Last).to_yyyy_mm_dd(),
        "2026-03-31"
    );
    assert_eq!(
        Date::from_year_month(2027, 01, DayOfMonth::Last).to_yyyy_mm_dd(),
        "2027-01-31"
    );
    assert_eq!(
        Date::from_year_month(2027, 12, DayOfMonth::Last).to_yyyy_mm_dd(),
        "2027-12-31"
    );
}

#[test]
fn parse_yyyy_mm_dd() {
    let raw = "1999?10?12";
    let date = Date::parse_yyyy_mm_dd(raw);
    assert_eq!(date.year(), 1999);
    assert_eq!(date.month(), 10);
    assert_eq!(date.day(), 12);
}

pub const ZDATE_OFFSET_RFC3339: [u8; 25] = *b"2001-01-01T00:00:00-08:00";

/// 2001-01-01T00:00:00-08:00
pub const ZDATE_SECONDS_DELTA: i64 = 0x3A503900;

/// Check that ZDATE_SECONDS_DELTA is the timestamp of ZDATE_OFFSET_RFC3339.
#[test]
fn zdate_seconds_delta() {
    use chrono::DateTime;

    let offset = core::str::from_utf8(&ZDATE_OFFSET_RFC3339).unwrap();
    let date = DateTime::parse_from_rfc3339(offset).unwrap();
    assert_eq!(date.timestamp(), ZDATE_SECONDS_DELTA);
}
