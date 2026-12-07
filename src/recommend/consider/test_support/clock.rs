use jiff::Timestamp;
use listen_clock::test_support::Manual;

pub(in crate::recommend::consider) const NOW: &str = "2026-08-15T12:00:00Z";

pub(in crate::recommend::consider) fn clock_at(rfc3339: &str) -> Manual {
	Manual::at(
		rfc3339
			.parse::<Timestamp>()
			.expect("an rfc3339 time")
			.try_into()
			.expect("a time the system clock holds"),
	)
}
