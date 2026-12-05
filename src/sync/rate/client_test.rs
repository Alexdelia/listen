use crate::sync::{
	rate::client::client,
	test_support::{client as declared_client, given},
};

#[test]
fn rating_turned_off_has_no_client_and_says_nothing() {
	let mut err = Vec::new();

	let found = client(false, &given(), &mut err).expect("no client is no error");

	assert!(found.is_none());
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn rating_turned_on_reads_the_client() {
	let found = client(true, &given(), &mut Vec::new())
		.expect("the client is read")
		.expect("a client is given");

	assert_eq!(
		(found.id, found.secret),
		(declared_client().id, declared_client().secret)
	);
}
