use chrono::DateTime;
use listen_clock::test_support::Manual;

pub(in crate::recommend::consider) const NOW: &str = "2026-08-15T12:00:00Z";

pub(in crate::recommend::consider) fn clock_at(rfc3339: &str) -> Manual {
	Manual::at(
		DateTime::parse_from_rfc3339(rfc3339)
			.expect("an rfc3339 time")
			.into(),
	)
}
