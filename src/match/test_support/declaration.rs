use std::{fs, path::PathBuf};

use crate::{r#match::test_support::MBID, test_support::Scratch};

pub(in crate::r#match) const EMPTY_DECLARATION: &str = "[\n]\n";

pub(in crate::r#match) fn declaration_in(scratch: &Scratch) -> PathBuf {
	declaration_holding(scratch, EMPTY_DECLARATION)
}

pub(in crate::r#match) fn declaration_holding(scratch: &Scratch, content: &str) -> PathBuf {
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, content).expect("the declaration is written");
	declaration
}

pub(in crate::r#match) fn entry_with(quality: &str) -> String {
	format!("[\n\t(s: \"{MBID}\", q: {quality}, playlist: []),\n]\n")
}
