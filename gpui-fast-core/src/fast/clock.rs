//! The platform clock's wall-clock time.

/// `PlatformClock::utc_now`.
pub(crate) fn utc_now() -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now()
}
