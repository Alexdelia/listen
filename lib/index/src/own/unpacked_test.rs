use crate::own::unpacked::stamped;

#[test]
fn a_dump_directory_without_its_timestamp_is_no_dump_to_count_off() {
	assert!(stamped("2026-07-12 00:00:04.001868+00:00"));
	assert!(stamped("2026-07-12 00:00:04"));
	assert!(!stamped("listen"));
	assert!(!stamped("LATEST"));
	assert!(!stamped(""));
}
