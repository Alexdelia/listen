use jiff::Timestamp;

use crate::utc_stamp::read;

#[test]
fn a_stamp_naming_no_offset_is_read_as_utc() {
	assert_eq!(
		read("%Y-%m-%d %H:%M:%S", "2026-07-12 00:00:04").map(Timestamp::as_second),
		Some(1_783_814_404)
	);
}

#[test]
fn a_stamp_the_format_does_not_fit_is_not_read() {
	assert_eq!(read("%Y-%m-%d %H:%M:%S", "listen"), None);
}
