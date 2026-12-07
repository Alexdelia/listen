use crate::{
	decide::Refuse,
	dump::{
		Pending, chain,
		incremental::test_support::{MEBI, TWO_MEBI},
		offered,
	},
	test_support::{accept::Accept, refusing::Refusing, said::said, unable::Unable},
};

const SAYING: &str = "incremental dump to read";
const OFFER: &str = "\n1 incremental dump to read, 2.00 MiB, each read once then deleted\n";

fn waiting() -> Pending {
	Pending {
		name: "listenbrainz-dump-2594-20260714000003-incremental".to_owned(),
		archive: "listenbrainz-spark-dump-20260714000003-incremental.tar".to_owned(),
		number: 2594,
		size: TWO_MEBI,
		reach: 20_260_714_000_003,
	}
}

#[test]
fn a_chain_a_previous_run_read_whole_asks_for_nothing() {
	let mut err = Vec::new();

	assert!(offered(&mut err, &[], SAYING, &Refuse).unwrap());
	assert_eq!(said(&err), "");
}

#[test]
fn a_chain_left_to_fetch_reads_nothing_when_the_answer_is_no() {
	let mut err = Vec::new();

	assert!(!offered(&mut err, &[&waiting()], SAYING, &Refuse).unwrap());
	assert_eq!(said(&err), OFFER);
}

#[test]
fn a_chain_left_to_fetch_is_read_when_the_answer_is_yes() {
	let mut err = Vec::new();

	assert!(offered(&mut err, &[&waiting()], SAYING, &Accept).unwrap());
	assert_eq!(said(&err), OFFER);
}

#[test]
fn an_offer_nobody_can_be_asked_about_is_an_error() {
	let error = offered(&mut Vec::new(), &[&waiting()], SAYING, &Unable)
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "no terminal to ask on");
}

#[test]
fn an_offer_that_cannot_be_said_is_never_put_to_the_question() {
	let mut err = Refusing::to_say("each read once");

	let error = offered(&mut err, &[&waiting()], SAYING, &Accept)
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused to say each read once");
}

#[test]
fn a_chain_is_laid_out_by_its_dump_and_its_bytes() {
	let first = waiting();
	let second = Pending {
		size: MEBI,
		..waiting()
	};

	let laid = chain(&[&first, &second]);

	assert_eq!(laid.dump, 2);
	assert_eq!(laid.byte, TWO_MEBI + MEBI);
}
