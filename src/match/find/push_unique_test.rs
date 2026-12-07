use crate::r#match::find::push_unique;

#[test]
fn a_new_item_is_pushed() {
	let mut list = vec!["a".to_owned()];

	push_unique(&mut list, "b".to_owned());

	assert_eq!(list, ["a", "b"]);
}

#[test]
fn an_empty_or_known_item_is_dropped() {
	let mut list = vec!["a".to_owned()];

	push_unique(&mut list, String::new());
	push_unique(&mut list, "a".to_owned());

	assert_eq!(list, ["a"]);
}
