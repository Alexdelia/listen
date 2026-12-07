use crate::{
	check::check,
	test_support::{no_terminal::no_terminal, typing::typing},
};

fn genre_list() -> Vec<String> {
	["pop", "rock", "jazz"].map(String::from).to_vec()
}

#[test]
fn check_returns_the_ticked_items() {
	let (_keyboard, term) = typing(" \x1b[B\x1b[B \n").expect("the keystroke is typed");

	assert_eq!(
		check(&term, "genre", &genre_list()).expect("check reads"),
		vec![0, 2]
	);
}

#[test]
fn check_returns_nothing_when_the_prompt_is_quit() {
	let (_keyboard, term) = typing("q").expect("the keystroke is typed");

	assert_eq!(
		check(&term, "genre", &genre_list()).expect("check reads"),
		Vec::<usize>::new()
	);
}

#[test]
fn check_without_a_terminal_is_an_error() {
	let error =
		check(&no_terminal(), "genre", &[String::from("pop")]).expect_err("no terminal is refused");

	assert!(format!("{error:?}").contains("no terminal"));
}
