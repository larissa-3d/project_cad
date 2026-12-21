//! What prefs · version_check.rs is held to.
//!
//! Closes #1187.
//! - found in review: a check under a day old is not due —
//!   `a_check_under_a_day_old_is_not_due`, a second short of the day included
//! - found in review: a check a day old or more is due, the very day
//!   included — `a_check_a_day_old_or_more_is_due`
//! - found in review: a check dated after now, the clock having been put back,
//!   is due rather than waited for —
//!   `a_check_dated_after_now_is_due_the_clock_having_been_put_back`
//!
//! The hour is given, never read: below the shell no file reads the clock,
//! tests included.

use chrono::TimeZone;

use super::*;

/// When the tests stand.
fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 16, 9, 30, 0)
        .single()
        .expect("a plain hour of a plain day")
}

/// A check made at `at`, nothing published.
fn checked_at(at: DateTime<Utc>) -> VersionCheck {
    VersionCheck {
        checked_at: at,
        latest: None,
    }
}

#[test]
fn a_check_under_a_day_old_is_not_due() {
    for (age, how_old) in [
        (TimeDelta::zero(), "made this instant"),
        (TimeDelta::hours(23), "23 hours old"),
        (
            TimeDelta::days(1) - TimeDelta::seconds(1),
            "a second short of a day old",
        ),
    ] {
        assert!(
            !checked_at(now() - age).is_due(now()),
            "a check {how_old} is taken for due",
        );
    }
}

#[test]
fn a_check_a_day_old_or_more_is_due() {
    for (age, how_old) in [
        (TimeDelta::days(1), "a day old to the second"),
        (TimeDelta::hours(25), "25 hours old"),
        (TimeDelta::days(30), "a month old"),
    ] {
        assert!(
            checked_at(now() - age).is_due(now()),
            "a check {how_old} is taken for one made under a day ago",
        );
    }
}

#[test]
fn a_check_dated_after_now_is_due_the_clock_having_been_put_back() {
    for (ahead, how_far) in [
        (TimeDelta::seconds(1), "a second"),
        (TimeDelta::hours(5), "5 hours"),
        (TimeDelta::days(3), "3 days"),
    ] {
        assert!(
            checked_at(now() + ahead).is_due(now()),
            "a check dated {how_far} after now is waited for, as if the clock could be trusted",
        );
    }
}
