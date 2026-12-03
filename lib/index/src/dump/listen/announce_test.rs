use crate::test_support::{refusing::Refusing, said::said};

use super::{
	announce::announce,
	offer::Offer,
	test_support::{DUMP, SIZE},
};

const OFFER: Offer = Offer {
	default: true,
	reason: "nothing to read from yet",
};

#[test]
fn the_dump_its_size_twice_and_the_reason_to_ask_are_said_in_that_order() {
	let mut err = Vec::new();

	announce(&mut err, DUMP, OFFER.reason, SIZE).unwrap();

	assert_eq!(
		said(&err),
		format!(
			"\nlisten dump {DUMP}: 2.00 KiB, +2.00 KiB unpacked, deleted once index built\n{}\n",
			OFFER.reason
		)
	);
}

#[test]
fn a_dump_line_that_cannot_be_said_stops_before_the_reason() {
	let mut err = Refusing::to_say("listen dump");

	let error = announce(&mut err, DUMP, OFFER.reason, SIZE).unwrap_err();

	assert_eq!(error.to_string(), "refused to say listen dump");
	assert_eq!(err.accepted(), b"");
}

#[test]
fn a_reason_that_cannot_be_said_is_reported() {
	let mut err = Refusing::to_say(OFFER.reason);

	let error = announce(&mut err, DUMP, OFFER.reason, SIZE).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("refused to say {}", OFFER.reason)
	);
}
