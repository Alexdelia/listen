use std::{env, fs, path::PathBuf};

use crate::declaration::parse::parse;

const FIRST: &str = "6678f68f-0e56-4105-a83c-50dc0361b73f";
const SECOND: &str = "d3b47582-8395-4b55-b428-b64eca7761d0";

fn written(name: &str, content: &str) -> PathBuf {
	let path = env::temp_dir().join(format!("declarative_listen_parse_{name}.ron"));
	fs::write(&path, content).unwrap();

	path
}

fn refused(name: &str, content: &str) -> Option<miette::Report> {
	let path = written(name, content);
	let refused = parse(&path).err();
	drop(fs::remove_file(&path));

	refused
}

fn labelled(refused: Option<&miette::Report>) -> Option<usize> {
	refused
		.and_then(|report| report.labels())
		.and_then(|mut label_list| label_list.next())
		.map(|label| label.offset())
}

#[test]
fn a_malformed_entry_is_labelled_where_ron_stopped() {
	let content = format!("[\n\t(s: \"{FIRST}\", q: 2, playlist: [] @),\n]\n");
	let said =
		refused("malformed", &content).map_or_else(String::new, |report| format!("{report:?}"));

	assert!(
		said.contains("declarative_listen_parse_malformed.ron"),
		"{said}"
	);
	assert!(said.contains("playlist: [] @)"), "{said}");
}

#[test]
fn a_malformed_entry_after_non_ascii_text_is_labelled_on_the_right_char() {
	let content = format!(
		"[\n\t// 小室哲哉 & のみこ\n\t(s: \"{FIRST}\", q: 2, playlist: [\"小室哲哉\"] @),\n]\n"
	);
	let refused = refused("non_ascii", &content);

	assert_eq!(labelled(refused.as_ref()), content.find('@'));
}

#[test]
fn a_duplicate_is_labelled_on_its_second_declaration() {
	let content = format!(
		"[\n\t(s: \"{FIRST}\", q: 2, playlist: []),\n\t(s: \"{SECOND}\", q: 3, playlist: []),\n\t(s: \"{FIRST}\", q: 4, playlist: []),\n]\n"
	);
	let refused = refused("duplicate", &content);
	let said = refused
		.as_ref()
		.map_or_else(String::new, |report| format!("{report:?}"));

	assert!(said.contains("duplicate source"), "{said}");
	assert_eq!(labelled(refused.as_ref()), content.rfind(FIRST));
}

#[test]
fn a_duplicate_first_seen_in_a_comment_or_another_case_labels_the_real_second_one() {
	let upper = FIRST.to_uppercase();
	let content = format!(
		"[\n\t// {upper} was moved\n\t(s: \"{FIRST}\", q: 2, playlist: []),\n\t(s: \"{upper}\", q: 4, playlist: []),\n]\n"
	);
	let refused = refused("duplicate_case", &content);

	assert_eq!(labelled(refused.as_ref()), content.rfind(&upper));
}
