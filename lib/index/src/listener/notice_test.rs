use crate::{
	dump::Search,
	listener::{
		notice::{looking, nameless, told},
		test_support::{ID, NAME, REACH},
	},
	test_support::{refusing::Refusing, said::said},
};

#[test]
fn a_name_is_said_to_be_looked_up_once() {
	let mut err = Vec::new();

	looking(&mut err, NAME).unwrap();

	assert_eq!(
		said(&err),
		"looking Alexdelia up in the listens dump, \
		which is what ties a name to the number its listens are dumped under, \
		once per name\n"
	);
}

#[test]
fn a_name_found_is_told_with_the_number_it_is_dumped_under() {
	let mut err = Vec::new();

	told(
		&mut err,
		NAME,
		&Search {
			id: Some(ID),
			reach: Some(REACH),
		},
		None,
	)
	.unwrap();

	assert_eq!(said(&err), "Alexdelia listens as 35598\n");
}

#[test]
fn a_name_looked_for_where_nothing_new_was_published_is_told_so() {
	let mut err = Vec::new();

	told(
		&mut err,
		NAME,
		&Search {
			id: None,
			reach: Some(REACH),
		},
		Some(REACH),
	)
	.unwrap();

	assert_eq!(
		said(&err),
		"no listens dump has been published since the one Alexdelia was already looked for in, \
		the listener the declaration singles out is used instead\n"
	);
}

#[test]
fn a_name_the_dump_read_never_heard_of_is_told_so() {
	let mut err = Vec::new();

	told(
		&mut err,
		NAME,
		&Search {
			id: None,
			reach: Some(REACH),
		},
		None,
	)
	.unwrap();

	assert_eq!(
		said(&err),
		"nothing was listened to under Alexdelia over the dump that was read, \
		the listener the declaration singles out is used instead\n"
	);
}

#[test]
fn a_name_that_cannot_be_looked_up_is_told_with_the_reason() {
	let mut err = Vec::new();

	nameless(&mut err, NAME, "rsync could not list").unwrap();

	assert_eq!(
		said(&err),
		"cannot look Alexdelia up, \
		the listener the declaration singles out is used instead\nrsync could not list\n"
	);
}

#[test]
fn a_notice_the_writer_refuses_is_an_error() {
	let search = Search {
		id: Some(ID),
		reach: None,
	};

	let looked = looking(&mut Refusing::to_say("looking"), NAME).unwrap_err();
	let found = told(&mut Refusing::to_say("listens as"), NAME, &search, None).unwrap_err();
	let unnamed = nameless(&mut Refusing::to_say("cannot look"), NAME, "why").unwrap_err();

	assert_eq!(looked.to_string(), "refused to say looking");
	assert_eq!(found.to_string(), "refused to say listens as");
	assert_eq!(unnamed.to_string(), "refused to say cannot look");
}
