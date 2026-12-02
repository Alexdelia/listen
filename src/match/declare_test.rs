use crate::{
	declaration::Q_MAX,
	r#match::declare::{Answer, answer, hint},
};

#[test]
fn enter_alone_declares_with_an_unknown_q() {
	assert_eq!(answer(""), Ok(Answer::Declare(None)));
	assert_eq!(answer("Y"), Ok(Answer::Declare(None)));
}

#[test]
fn a_typed_q_declares_with_it() {
	assert_eq!(answer("0"), Ok(Answer::Declare(Some(0))));
	assert_eq!(answer("4"), Ok(Answer::Declare(Some(Q_MAX))));
}

#[test]
fn answering_no_declines() {
	assert_eq!(answer("n"), Ok(Answer::Decline));
	assert_eq!(answer("No"), Ok(Answer::Decline));
}

#[test]
fn an_answer_reads_back_as_what_it_declares() {
	let read = |answer: Answer| console::strip_ansi_codes(&answer.to_string()).into_owned();

	assert_eq!(read(Answer::Declare(None)), "yes");
	assert_eq!(read(Answer::Declare(Some(3))), "q3");
	assert_eq!(read(Answer::Decline), "no");
}

#[test]
fn the_hint_offers_yes_no_and_every_q() {
	assert_eq!(console::strip_ansi_codes(&hint()), "[Y/n/0/1/2/3/4]");
}

#[test]
fn a_q_out_of_range_or_anything_else_is_refused() {
	assert!(answer("5").is_err());
	assert!(answer("-1").is_err());
	assert!(answer("q3").is_err());
}
