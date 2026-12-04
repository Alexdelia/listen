use crate::outlier::{
	render::{listing::listed, undeclared::CAP},
	test_support::undeclared,
};

#[test]
fn the_whole_list_is_written_out_under_a_header_however_little_of_it_is_printed() {
	let listed = listed(&undeclared(CAP + 7)).unwrap_or_default();
	let mut line = listed.lines();

	assert_eq!(line.next(), Some("mbid,listen,track,artist"));
	assert_eq!(line.count(), CAP + 7);
}

#[test]
fn every_listen_is_one_row_of_its_own_columns() {
	let listed = listed(&undeclared(1)).unwrap_or_default();

	assert!(!listed.contains('\x1b'), "{listed}");
	assert!(
		listed.contains("00000000-0000-0000-0000-000000000000,9,Fairy Dance,UNDEAD CORPORATION"),
		"{listed}"
	);
}

#[test]
fn nothing_undeclared_writes_nothing() {
	assert_eq!(listed(&[]).unwrap(), "");
}

#[test]
fn a_field_holding_a_comma_is_quoted() {
	let mut list = undeclared(1);
	list[0].track = "Dance, Fairy".to_owned();

	let listed = listed(&list).unwrap();

	assert!(
		listed.contains(",9,\"Dance, Fairy\",UNDEAD CORPORATION"),
		"{listed}"
	);
}
