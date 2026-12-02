use crate::{
	declaration::Source,
	outlier::{
		analyze::Undeclared,
		render::{CAP, listed, more},
	},
};

fn undeclared(count: usize) -> Vec<Undeclared> {
	(0..count)
		.map(|i| Undeclared {
			mbid: Source::from_u128(i as u128),
			listen: 9,
			track: "Fairy Dance".to_string(),
			artist: "UNDEAD CORPORATION".to_string(),
		})
		.collect()
}

#[test]
fn the_whole_list_is_written_out_under_a_header_however_little_of_it_is_printed() {
	let listed = listed(&undeclared(CAP + 7)).unwrap_or_default();
	let mut line = listed.lines();

	assert_eq!(line.next(), Some("mbid,listen,track,artist"));
	assert_eq!(line.count(), CAP + 7);
}

#[test]
fn the_cap_holds_back_what_is_printed_not_what_is_written() {
	assert_eq!(more(&undeclared(CAP)), 0);
	assert_eq!(more(&undeclared(CAP + 3)), 3);
	assert_eq!(
		listed(&undeclared(CAP)).unwrap_or_default().lines().count(),
		CAP + 1
	);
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
