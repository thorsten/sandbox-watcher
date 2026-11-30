//! The one point in time type of the app: an instant in UTC.
//!
//! Every timestamp in the model, in the history file and on the bridge to
//! the webview is a [`Timestamp`]. It serialises as RFC 3339 with a `Z`
//! suffix and no, three, six or nine fractional digits, which is what
//! earlier versions wrote, so stored history stays readable and
//! `fixtures/contracts/` does not change. Durations are [`Duration`].

use std::fmt;
use std::ops::{Add, Sub};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::format_description::well_known::Rfc3339;
use time::{Date, Month, OffsetDateTime, Time, UtcDateTime};

pub use time::Duration;

/// An instant, always held in UTC.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(UtcDateTime);

impl Timestamp {
    /// The earliest instant there is; "since ever" in queries.
    pub const MIN: Self = Self(UtcDateTime::MIN);

    pub fn now() -> Self {
        Self(UtcDateTime::now())
    }

    /// Seconds since the Unix epoch.
    pub fn from_unix(seconds: i64) -> Option<Self> {
        UtcDateTime::from_unix_timestamp(seconds).ok().map(Self)
    }

    /// Milliseconds since the Unix epoch.
    pub fn from_unix_millis(millis: i64) -> Option<Self> {
        Self::from_unix_nanos_wide(i128::from(millis) * 1_000_000)
    }

    /// Nanoseconds since the Unix epoch.
    pub fn from_unix_nanos(nanos: i64) -> Option<Self> {
        Self::from_unix_nanos_wide(i128::from(nanos))
    }

    fn from_unix_nanos_wide(nanos: i128) -> Option<Self> {
        UtcDateTime::from_unix_timestamp_nanos(nanos).ok().map(Self)
    }

    /// A calendar date and wall clock time in UTC; `None` when it does not
    /// exist (month 13, 30 February, hour 24).
    pub fn from_ymd_hms(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Option<Self> {
        let date = Date::from_calendar_date(year, Month::try_from(month).ok()?, day).ok()?;
        let time = Time::from_hms(hour, minute, second).ok()?;
        Some(Self(UtcDateTime::new(date, time)))
    }

    /// Parse RFC 3339 with any offset, as agents and runtimes write it.
    pub fn parse_rfc3339(text: &str) -> Option<Self> {
        OffsetDateTime::parse(text, &Rfc3339).ok().map(Self::from)
    }

    /// The serialised form, for example `2026-10-30T10:00:00Z`.
    pub fn to_rfc3339(self) -> String {
        self.to_string()
    }

    /// Seconds since the Unix epoch.
    pub fn unix(self) -> i64 {
        self.0.unix_timestamp()
    }

    /// Milliseconds since the Unix epoch.
    pub fn unix_millis(self) -> i64 {
        (self.0.unix_timestamp_nanos() / 1_000_000) as i64
    }

    /// Calendar and clock fields in UTC.
    pub fn utc(self) -> UtcDateTime {
        self.0
    }
}

impl From<OffsetDateTime> for Timestamp {
    fn from(value: OffsetDateTime) -> Self {
        Self(value.to_utc())
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t = self.0;
        let year = t.year();
        if (0..=9999).contains(&year) {
            write!(f, "{year:04}")?;
        } else {
            write!(f, "{year:+05}")?;
        }
        write!(
            f,
            "-{:02}-{:02}T{:02}:{:02}:{:02}",
            u8::from(t.month()),
            t.day(),
            t.hour(),
            t.minute(),
            t.second()
        )?;
        let nanos = t.nanosecond();
        if nanos == 0 {
            // Whole seconds carry no fraction.
        } else if nanos.is_multiple_of(1_000_000) {
            write!(f, ".{:03}", nanos / 1_000_000)?;
        } else if nanos.is_multiple_of(1_000) {
            write!(f, ".{:06}", nanos / 1_000)?;
        } else {
            write!(f, ".{nanos:09}")?;
        }
        f.write_str("Z")
    }
}

impl fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse_rfc3339(&text).ok_or_else(|| {
            serde::de::Error::custom(format!("not an RFC 3339 date and time: {text}"))
        })
    }
}

impl Add<Duration> for Timestamp {
    type Output = Self;

    fn add(self, rhs: Duration) -> Self {
        Self(self.0 + rhs)
    }
}

impl Sub<Duration> for Timestamp {
    type Output = Self;

    fn sub(self, rhs: Duration) -> Self {
        Self(self.0 - rhs)
    }
}

impl Sub for Timestamp {
    type Output = Duration;

    fn sub(self, rhs: Self) -> Duration {
        self.0 - rhs.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(t: Timestamp) -> String {
        serde_json::to_string(&t).unwrap()
    }

    #[test]
    fn serialises_like_the_history_files_written_so_far() {
        let whole = Timestamp::from_ymd_hms(2026, 10, 30, 10, 0, 0).unwrap();
        assert_eq!(json(whole), "\"2026-10-30T10:00:00Z\"");
        assert_eq!(whole.to_rfc3339(), "2026-10-30T10:00:00Z");

        let millis = Timestamp::from_unix_millis(1_761_810_001_500).unwrap();
        assert_eq!(json(millis), "\"2025-10-30T07:40:01.500Z\"");

        let micros = Timestamp::from_unix_nanos(1_761_810_001_000_250_000).unwrap();
        assert_eq!(json(micros), "\"2025-10-30T07:40:01.000250Z\"");

        let nanos = Timestamp::from_unix_nanos(1_761_810_001_000_000_007).unwrap();
        assert_eq!(json(nanos), "\"2025-10-30T07:40:01.000000007Z\"");
    }

    #[test]
    fn reads_every_fraction_length_and_any_offset() {
        for text in [
            "2026-10-30T10:00:00Z",
            "2026-10-30T10:00:00.5Z",
            "2026-10-30T10:00:00.123Z",
            "2026-10-30T10:00:00.123456Z",
            "2026-10-30T10:00:00.123456789Z",
            "2026-10-30T10:00:00+00:00",
        ] {
            let parsed: Timestamp = serde_json::from_str(&format!("\"{text}\"")).unwrap();
            assert_eq!(parsed.unix(), 1_793_354_400, "{text}");
        }
        let berlin = Timestamp::parse_rfc3339("2026-10-30T11:00:00+01:00").unwrap();
        assert_eq!(berlin.to_rfc3339(), "2026-10-30T10:00:00Z");
        assert_eq!(berlin.utc().hour(), 10);
    }

    #[test]
    fn round_trips_what_it_writes() {
        for nanos in [0, 1_500_000, 250_000, 7] {
            let t = Timestamp::from_unix_nanos(1_761_810_001_000_000_000 + nanos).unwrap();
            let back: Timestamp = serde_json::from_str(&json(t)).unwrap();
            assert_eq!(back, t);
        }
    }

    #[test]
    fn rejects_what_is_not_a_date() {
        assert!(Timestamp::parse_rfc3339("t").is_none());
        assert!(Timestamp::parse_rfc3339("2026-10-30").is_none());
        assert!(serde_json::from_str::<Timestamp>("\"yesterday\"").is_err());
        assert!(serde_json::from_str::<Timestamp>("1761810000").is_err());
        assert!(Timestamp::from_ymd_hms(2026, 2, 30, 0, 0, 0).is_none());
        assert!(Timestamp::from_ymd_hms(2026, 13, 1, 0, 0, 0).is_none());
        assert!(Timestamp::from_ymd_hms(2026, 1, 1, 24, 0, 0).is_none());
    }

    #[test]
    fn unix_conversions_and_arithmetic() {
        let t = Timestamp::from_unix(1_761_810_000).unwrap();
        assert_eq!(t.unix(), 1_761_810_000);
        assert_eq!(t.unix_millis(), 1_761_810_000_000);
        let later = t + Duration::seconds(90);
        assert_eq!((later - t).whole_seconds(), 90);
        assert_eq!(later - Duration::seconds(90), t);
        assert!(Timestamp::MIN < t);
        assert!(later > t);
    }
}
