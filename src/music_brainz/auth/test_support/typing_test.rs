use crate::music_brainz::auth::test_support::typing;

#[test]
fn what_is_typed_is_read_from_the_terminal_that_comes_back() {
	let (_keyboard, term) = typing("hello\n");

	assert_eq!(term.read_line().expect("a line is read"), "hello");
}
