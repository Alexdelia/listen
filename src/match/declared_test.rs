use crate::r#match::declared::q_in;

const DECLARATION: &str = concat!(
	r#"[
	(s: "6678f68f-0e56-4105-a83c-50dc0361b73f", q: 2, playlist: ["charged"]),
	"#,
	"//",
	r#" (s: "43f9ffb6-05b6-4b66-b298-c3dc90e91eac", q: 1, playlist: []),
	(s: "d3b47582-8395-4b55-b428-b64eca7761d0", q: ?, playlist: []),
]"#,
);

#[test]
fn a_declared_mbid_reads_back_its_q() {
	assert_eq!(
		q_in(DECLARATION, "6678f68f-0e56-4105-a83c-50dc0361b73f"),
		Some("2")
	);
}

#[test]
fn an_entry_still_waiting_for_its_q_is_declared() {
	assert_eq!(
		q_in(DECLARATION, "d3b47582-8395-4b55-b428-b64eca7761d0"),
		Some("?")
	);
}

#[test]
fn a_commented_out_entry_is_not_declared() {
	assert_eq!(
		q_in(DECLARATION, "43f9ffb6-05b6-4b66-b298-c3dc90e91eac"),
		None
	);
}

#[test]
fn an_mbid_is_found_whatever_its_case() {
	assert_eq!(
		q_in(DECLARATION, "6678F68F-0E56-4105-A83C-50DC0361B73F"),
		Some("2")
	);
}

#[test]
fn an_unknown_mbid_is_not_declared() {
	assert_eq!(
		q_in(DECLARATION, "b830bfe2-17eb-4826-8ec8-0b5fe62f8768"),
		None
	);
}
