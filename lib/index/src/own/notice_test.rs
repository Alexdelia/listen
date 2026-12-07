use crate::{
	own::notice::{
		already_counted, counts_unreadable, out_of_reach, stays_out, unpacked_unstamped,
		window_unstamped,
	},
	test_support::{refusing::Refusing, said::said},
};

const REACHED: &str = "2026-07-12 00:00:04.001868+00:00";
const END: &str = "2026-07-13 00:00:02.000000+00:00";
const NAME: &str = "listenbrainz-dump-2026-07-13";

#[test]
fn an_unpacked_dump_without_a_timestamp_is_said_to_stay_out_of_the_counts() {
	let mut err = Vec::new();

	unpacked_unstamped(&mut err, "listen").unwrap();

	assert_eq!(
		said(&err),
		"the unpacked dump listen carries no readable timestamp, \
		its listens stay out of the counts until it is fetched again\n"
	);
}

#[test]
fn counts_stopping_at_no_timestamp_are_said_to_need_a_refresh() {
	let mut err = Vec::new();

	counts_unreadable(&mut err, "LATEST").unwrap();

	assert_eq!(
		said(&err),
		"the counts stop at LATEST, which is no timestamp to hold a dump against, \
		nothing is folded onto them, --refresh reads the dump up again to clear it\n"
	);
}

#[test]
fn a_window_without_a_timestamp_is_said_to_be_left_for_the_next_dump_to_miss() {
	let mut err = Vec::new();

	window_unstamped(&mut err, NAME).unwrap();

	assert_eq!(
		said(&err),
		"listenbrainz-dump-2026-07-13 carries no timestamp the counts can be held against, \
		nothing of it is folded in and the window it covers is left for the next one to miss\n"
	);
}

#[test]
fn a_window_no_dump_covers_is_said_to_stay_out_of_the_count() {
	let mut err = Vec::new();

	out_of_reach(&mut err, REACHED, END).unwrap();

	assert_eq!(
		said(&err),
		"nothing published covers 2026-07-12 00:00:04.001868+00:00 \
		to 2026-07-13 00:00:02.000000+00:00, those listens stay out of the count\n"
	);
}

#[test]
fn a_dump_reaching_back_into_the_count_is_said_to_be_skipped() {
	let mut err = Vec::new();

	already_counted(&mut err, NAME).unwrap();

	assert_eq!(
		said(&err),
		"listenbrainz-dump-2026-07-13 reaches back into what the count already holds, \
		skipped rather than counted twice\n"
	);
}

#[test]
fn a_window_left_out_with_a_skipped_dump_is_said_so() {
	let mut err = Vec::new();

	stays_out(&mut err, REACHED, END).unwrap();

	assert_eq!(
		said(&err),
		"2026-07-12 00:00:04.001868+00:00 to 2026-07-13 00:00:02.000000+00:00 \
		stays out of the count with it\n"
	);
}

#[test]
fn a_notice_the_writer_refuses_is_an_error() {
	let unpacked = unpacked_unstamped(&mut Refusing::to_say("unpacked dump"), NAME).unwrap_err();
	let counts = counts_unreadable(&mut Refusing::to_say("counts stop"), REACHED).unwrap_err();
	let window = window_unstamped(&mut Refusing::to_say("carries no timestamp"), NAME).unwrap_err();

	assert_eq!(unpacked.to_string(), "refused to say unpacked dump");
	assert_eq!(counts.to_string(), "refused to say counts stop");
	assert_eq!(window.to_string(), "refused to say carries no timestamp");
}
