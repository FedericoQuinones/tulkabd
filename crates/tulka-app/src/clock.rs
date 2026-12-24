//! The current time, in the two forms the app stores and shows.

use jiff::Timestamp;

/// Milliseconds since the Unix epoch.
pub(crate) fn now_ms() -> i64 {
    Timestamp::now().as_millisecond()
}

/// UTC as RFC 3339 with milliseconds, like `2026-01-02T03:04:05.678Z`.
pub(crate) fn now_rfc3339() -> String {
    rfc3339(Timestamp::now())
}

fn rfc3339(at: Timestamp) -> String {
    format!("{at:.3}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_always_has_three_decimals_and_z() {
        let at = |ms| rfc3339(Timestamp::from_millisecond(ms).unwrap());
        assert_eq!(at(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(at(1_767_323_045_678), "2026-01-02T03:04:05.678Z");
    }
}
