use std::{ffi::OsString, fs, io::Write, path::Path};

use console::{Term, strip_ansi_codes};
use listen_prompt::test_support::typing::typing;
use smol::block_on;

use crate::{
	r#match::{
		desk::Desk,
		run::run_on,
		test_support::{
			Bench, EMPTY_DECLARATION, MBID,
			declaration::{declaration_holding, declaration_in},
		},
	},
	test_support::Scratch,
	world::test_support::RefusingOn,
};

pub(in crate::r#match) struct Played {
	pub declaration: String,
	pub declared: miette::Result<bool>,
	pub out: String,
	pub program: Vec<OsString>,
	pub suggested: Vec<Option<String>>,
}

pub(in crate::r#match) fn matched(
	bench: &Bench,
	declaration: &Path,
	out: &mut (dyn Write + Send),
	term: &Term,
	recommend: bool,
) -> (miette::Result<bool>, Vec<Option<String>>) {
	let mut desk = Desk {
		declaration,
		out,
		recommend,
		term,
	};

	let declared = block_on(run_on(&mut desk, &bench.reach(), MBID, &mut Vec::new()));

	(declared, bench.suggested.taken())
}

pub(in crate::r#match) fn play(
	name: &str,
	bench: &Bench,
	keystroke: &str,
	recommend: bool,
) -> Played {
	play_on(name, bench, keystroke, recommend, EMPTY_DECLARATION)
}

pub(in crate::r#match) fn play_on(
	name: &str,
	bench: &Bench,
	keystroke: &str,
	recommend: bool,
	content: &str,
) -> Played {
	let scratch = Scratch::new(name);
	let declaration = declaration_holding(&scratch, content);
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");
	let mut out = Vec::new();

	let (declared, suggested) = matched(bench, &declaration, &mut out, &term, recommend);

	Played {
		declared,
		declaration: fs::read_to_string(&declaration).unwrap(),
		out: strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned(),
		program: bench
			.script
			.calls()
			.iter()
			.map(|call| call.program().to_owned())
			.collect(),
		suggested,
	}
}

pub(in crate::r#match) fn failure(
	bench: &Bench,
	declaration: &Path,
	out: &mut (dyn Write + Send),
	term: &Term,
	recommend: bool,
) -> String {
	let (declared, _started) = matched(bench, declaration, out, term, recommend);

	assert!(!bench.suggested.ended().contains(&"attached"));
	declared.unwrap_err().to_string()
}

pub(in crate::r#match) fn refused_on(word: &'static str, bench: &Bench, keystroke: &str) -> String {
	let scratch = Scratch::new("refused");
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");

	failure(
		bench,
		&declaration_in(&scratch),
		&mut RefusingOn(word),
		&term,
		false,
	)
}

pub(in crate::r#match) fn stopped(bench: &Bench, keystroke: &str, recommend: bool) -> String {
	let scratch = Scratch::new("stopped");
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");

	failure(
		bench,
		&declaration_in(&scratch),
		&mut Vec::new(),
		&term,
		recommend,
	)
}

pub(in crate::r#match) fn undeclarable(bench: &Bench, keystroke: &str) {
	let scratch = Scratch::new("undeclarable");
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");
	let absent = scratch.path().join("listen.ron");

	let error = failure(bench, &absent, &mut Vec::new(), &term, false);

	assert_eq!(error, format!("cannot read {}", absent.display()));
}

pub(in crate::r#match) fn program(list: &[&str]) -> Vec<OsString> {
	list.iter().map(OsString::from).collect()
}
