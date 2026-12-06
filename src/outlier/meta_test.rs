use crate::{
	declaration::{Entry, Source},
	outlier::{meta::declared, test_support::tagged},
	test_support::Scratch,
};

fn entry(source: Source) -> Entry {
	Entry {
		source,
		quality: 3,
		playlist: Vec::new(),
	}
}

#[test]
fn a_declared_entry_carries_the_title_and_artist_tagged_in_its_recording() {
	let scratch = Scratch::new("meta_tagged");
	let source = Source::from_u128(1);
	tagged(scratch.path(), source, "Fairy Dance", "UNDEAD CORPORATION");

	let meta = declared(scratch.path(), &[entry(source)]);

	assert_eq!(
		meta.get(&source),
		Some(&("Fairy Dance".to_owned(), "UNDEAD CORPORATION".to_owned()))
	);
}

#[test]
fn a_declared_entry_whose_recording_is_not_in_the_directory_is_left_out() {
	let scratch = Scratch::new("meta_missing");

	let meta = declared(scratch.path(), &[entry(Source::from_u128(2))]);

	assert!(meta.is_empty());
}
