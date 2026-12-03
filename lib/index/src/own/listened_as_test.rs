use std::fs;

use crate::{
	own::{
		listened_as::listened_as,
		test_support::{OWN, indexed, known},
	},
	test_support::{reply::printed, said::said, scripted::Scripted},
};

const NAME: &str = "Alexdelia";
const NAMED: u32 = 35598;

#[test]
fn the_listener_the_dump_names_is_the_one_listened_as() {
	let scripted = Scripted::new("listened_as_named", Vec::new());
	known(scripted.cache(), NAME, NAMED);
	indexed(scripted.cache());

	let own = listened_as(&scripted.source(), &mut Vec::new(), NAME).unwrap();

	assert_eq!(own, Some(NAMED));
}

#[test]
fn a_listener_the_dump_cannot_name_is_the_own_one_the_index_was_built_for() {
	let scripted = Scripted::new("listened_as_indexed", vec![printed("")]);
	indexed(scripted.cache());
	let mut err = Vec::new();

	let own = listened_as(&scripted.source(), &mut err, NAME).unwrap();

	assert_eq!(own, Some(OWN));
	assert!(said(&err).starts_with("looking Alexdelia up"));
}

#[test]
fn a_listener_nobody_can_name_is_listened_as_by_none() {
	let scripted = Scripted::new("listened_as_nameless", vec![printed("")]);

	assert_eq!(
		listened_as(&scripted.source(), &mut Vec::new(), NAME).unwrap(),
		None
	);
}

#[test]
fn a_listener_cache_that_cannot_be_read_stops_the_lookup() {
	let scripted = Scripted::new("listened_as_unreadable", Vec::new());
	let path = scripted.cache().join("listener").join("Alexdelia.json");
	fs::create_dir_all(&path).unwrap();

	let error = listened_as(&scripted.source(), &mut Vec::new(), NAME).unwrap_err();

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
}
