use std::fs;

use crate::{
	absorb::test_support::{BUILT, NEXT, built_in, day, pending, published},
	absorption::absorbed,
	decide::Refuse,
	index::{self, layout::META},
	test_support::{
		accept::Accept, chain::listing, pulled::pulled, refusing::Refusing, reply::printed,
		said::said, scripted::Scripted, unable::Unable,
	},
};

const KEEPING: &str = "cannot read what is published, keeping the index as it stands";

#[test]
fn nothing_published_since_leaves_the_index_as_it_stands() {
	let scripted = Scripted::new("absorption_nothing", vec![printed("")]);
	let meta = built_in(scripted.cache());
	let mut out = Vec::new();

	absorbed(
		&index::dir(scripted.cache()),
		&scripted.source(),
		&mut out,
		&Unable,
	)
	.unwrap();

	assert_eq!(scripted.script().calls().len(), 1);
	assert_eq!(said(&out), "");
	let stood = index::meta::read(&index::dir(scripted.cache())).unwrap();
	assert_eq!(stood.covered(), meta.covered());
}

#[test]
fn a_listing_that_cannot_be_read_leaves_the_index_as_it_stands_and_says_so() {
	let scripted = Scripted::new("absorption_unlisted", Vec::new());
	drop(built_in(scripted.cache()));
	let mut out = Vec::new();

	absorbed(
		&index::dir(scripted.cache()),
		&scripted.source(),
		&mut out,
		&Unable,
	)
	.unwrap();

	assert!(said(&out).starts_with(KEEPING), "{}", said(&out));
}

#[test]
fn a_writer_refusing_the_listing_failure_stops_the_absorption() {
	let scripted = Scripted::new("absorption_unsaid", Vec::new());
	drop(built_in(scripted.cache()));

	let failure = absorbed(
		&index::dir(scripted.cache()),
		&scripted.source(),
		&mut Refusing::to_say(KEEPING),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), format!("refused to say {KEEPING}"));
}

#[test]
fn an_index_whose_meta_cannot_be_read_absorbs_nothing() {
	let scripted = Scripted::new("absorption_unmeta", Vec::new());
	drop(built_in(scripted.cache()));
	let dir = index::dir(scripted.cache());
	fs::write(dir.join(META), b"not json").unwrap();

	let failure = absorbed(&dir, &scripted.source(), &mut Vec::new(), &Unable).unwrap_err();

	assert!(failure.to_string().contains("cannot read"), "{failure}");
	assert_eq!(scripted.script().calls(), Vec::new());
}

#[test]
fn a_published_dump_the_person_declines_is_never_downloaded() {
	let scripted = Scripted::new("absorption_declined", vec![listing(&[&pending()])]);
	drop(built_in(scripted.cache()));
	let mut out = Vec::new();

	absorbed(
		&index::dir(scripted.cache()),
		&scripted.source(),
		&mut out,
		&Refuse,
	)
	.unwrap();

	assert_eq!(scripted.script().calls().len(), 1);
	assert!(
		said(&out).contains("1 incremental dump to absorb, 1.00 MiB, each read once then deleted"),
		"{}",
		said(&out)
	);
}

#[test]
fn a_published_dump_is_absorbed_into_the_index_when_the_person_agrees() {
	let pending = pending();
	let scripted = Scripted::new(
		"absorption_agreed",
		[vec![listing(&[&pending])], pulled()].concat(),
	);
	drop(built_in(scripted.cache()));
	published(scripted.cache(), &pending, &day());
	let mut out = Vec::new();

	absorbed(
		&index::dir(scripted.cache()),
		&scripted.source(),
		&mut out,
		&Accept,
	)
	.unwrap();

	let meta = index::meta::read(&index::dir(scripted.cache())).unwrap();
	assert_eq!(meta.reached.as_deref(), Some(NEXT));
	assert_eq!(meta.through, Some(2594));
	assert_eq!(meta.dump, BUILT);
	assert!(
		said(&out).contains("index absorbed up to"),
		"{}",
		said(&out)
	);
}
