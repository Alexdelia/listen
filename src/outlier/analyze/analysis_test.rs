use std::collections::HashMap;

use crate::{
	declaration::{Entry, Quality, Source},
	outlier::{
		age::Age,
		analyze::{
			Record,
			analysis::{Analysis, MIN_DAY, analyze},
		},
		fetch::{Listen, ListenCount},
		gap::{Covered, Window},
		meta::Meta,
	},
};

fn id(name: &str) -> Source {
	let mut bytes = [0; 16];
	bytes[..name.len()].copy_from_slice(name.as_bytes());
	Source::from_bytes(bytes)
}

fn entry(name: &str, quality: Quality) -> Entry {
	Entry {
		source: id(name),
		quality,
		playlist: vec![],
	}
}

fn covered(ago: u64) -> Covered {
	Covered { ago, gap: vec![] }
}

fn play(count: u32, track: &str, artist: &str) -> Listen {
	Listen {
		artist: artist.to_owned(),
		count,
		track: track.to_owned(),
	}
}

#[test]
fn overrated_and_underrated() {
	let sample = [
		("low-a", 1, 1),
		("low-b", 1, 2),
		("low-outlier", 1, 100),
		("high-a", 4, 100),
		("high-b", 4, 99),
		("high-outlier", 4, 1),
	];

	let list = sample
		.into_iter()
		.map(|(name, quality, _)| entry(name, quality))
		.collect::<Vec<_>>();
	let count = sample
		.into_iter()
		.map(|(name, _, listen)| (id(name), play(listen, "", "")))
		.collect::<ListenCount>();
	let age = sample
		.into_iter()
		.map(|(name, _, _)| (id(name), 100))
		.collect::<Age>();

	let analysis = analyze(&list, &count, &age, &Meta::new(), &covered(0));

	let by_mbid = analysis
		.outlier
		.iter()
		.map(|record| (record.mbid, record))
		.collect::<HashMap<Source, &Record>>();

	assert_eq!(analysis.outlier.len(), 2);
	assert_eq!(by_mbid[&id("low-outlier")].observed, 4);
	assert_eq!(by_mbid[&id("high-outlier")].observed, 1);
}

#[test]
fn the_outliers_furthest_from_their_declaration_come_first_then_the_most_listened() {
	let sample = [
		("low-a", 1, 1),
		("low-b", 1, 2),
		("low-outlier", 1, 100),
		("mid-a", 2, 50),
		("mid-b", 2, 50),
		("mid-outlier", 2, 100),
		("high-a", 4, 100),
		("high-b", 4, 99),
		("high-outlier", 4, 1),
	];
	let list = sample
		.into_iter()
		.map(|(name, quality, _)| entry(name, quality))
		.collect::<Vec<_>>();
	let count = sample
		.into_iter()
		.map(|(name, _, listen)| (id(name), play(listen, "", "")))
		.collect::<ListenCount>();
	let age = sample
		.into_iter()
		.map(|(name, _, _)| (id(name), 100))
		.collect::<Age>();

	let analysis = analyze(&list, &count, &age, &Meta::new(), &covered(0));

	assert_eq!(
		outlier_mbid(&analysis),
		[id("low-outlier"), id("high-outlier"), id("mid-outlier")]
	);
}

#[test]
fn missing_listen_counts_as_zero() {
	let list = vec![entry("declared", 4)];
	let age = Age::from([(id("declared"), 100)]);

	let analysis = analyze(&list, &ListenCount::new(), &age, &Meta::new(), &covered(0));

	assert_eq!(analysis.outlier.len(), 0);
	assert_eq!(analysis.median.get(&4), Some(&0.0_f64));
}

#[test]
fn young_entry_is_excluded() {
	let list = vec![entry("fresh", 4)];
	let count = ListenCount::from([(id("fresh"), play(1, "", ""))]);
	let age = Age::from([(id("fresh"), MIN_DAY - 1)]);

	let analysis = analyze(&list, &count, &age, &Meta::new(), &covered(0));

	assert!(analysis.median.is_empty());
	assert!(analysis.outlier.is_empty());
}

#[test]
fn listen_matched_across_mbid() {
	let list = vec![entry("a", 1), entry("b", 4), entry("hole", 4)];
	let count = ListenCount::from([
		(id("a"), play(1, "A", "X")),
		(id("b"), play(100, "B", "Y")),
		(id("scrobbled"), play(100, "Hole Song", "Z")),
	]);
	let age = sample_age(&["a", "b", "hole"]);
	let meta = Meta::from([(id("hole"), ("Hole Song".to_owned(), "Z".to_owned()))]);

	let analysis = analyze(&list, &count, &age, &meta, &covered(0));

	assert!(!undeclared_mbid(&analysis).contains(&id("scrobbled")));
	assert!(!outlier_mbid(&analysis).contains(&id("hole")));
}

#[test]
fn version_listen_stays_on_its_own_version() {
	let list = vec![entry("original", 1), entry("remix", 4)];
	let count = ListenCount::from([
		(id("play-original"), play(10, "Collide", "Hellberg")),
		(
			id("play-remix"),
			play(100, "Collide (Astronaut & Barely Alive remix)", "Hellberg"),
		),
	]);
	let age = sample_age(&["original", "remix"]);
	let meta = Meta::from([
		(
			id("original"),
			("Collide".to_owned(), "Hellberg".to_owned()),
		),
		(
			id("remix"),
			(
				"Collide (Astronaut & Barely Alive remix)".to_owned(),
				"Hellberg".to_owned(),
			),
		),
	]);

	let analysis = analyze(&list, &count, &age, &meta, &covered(0));

	assert_eq!(analysis.median.get(&1), Some(&0.1_f64));
	assert_eq!(analysis.median.get(&4), Some(&1.0_f64));
}

#[test]
fn wrong_artist_still_matches_a_unique_title() {
	let list = vec![entry("declared", 3)];
	let count = ListenCount::from([(
		id("mismatched"),
		play(30, "Gnossienne no. 1", "Pascal Rogé"),
	)]);
	let age = sample_age(&["declared"]);
	let meta = Meta::from([(
		id("declared"),
		("Gnossienne no. 1".to_owned(), "Otto Tolonen".to_owned()),
	)]);

	let analysis = analyze(&list, &count, &age, &meta, &covered(0));

	assert!(analysis.undeclared.is_empty());
	assert_eq!(analysis.matched, 1);
}

#[test]
fn a_listen_matching_no_entry_stays_undeclared() {
	let list = vec![entry("declared", 3)];
	let count = ListenCount::from([(id("elsewhere"), play(30, "Hurt", "Johnny Cash"))]);
	let age = sample_age(&["declared"]);
	let meta = Meta::from([(
		id("declared"),
		("Gnossienne no. 1".to_owned(), "Otto Tolonen".to_owned()),
	)]);

	let analysis = analyze(&list, &count, &age, &meta, &covered(0));

	assert_eq!(undeclared_mbid(&analysis), [id("elsewhere")]);
	assert_eq!(analysis.matched, 0);
}

#[test]
fn ambiguous_title_stays_undeclared() {
	let list = vec![entry("cover-a", 2), entry("cover-b", 2)];
	let count = ListenCount::from([(id("other-cover"), play(9, "Bad Apple!!", "Mini Miku"))]);
	let age = sample_age(&["cover-a", "cover-b"]);
	let meta = Meta::from([
		(
			id("cover-a"),
			(
				"Bad Apple!!".to_owned(),
				"RichaadEB & Cristina Vee".to_owned(),
			),
		),
		(
			id("cover-b"),
			("Bad Apple".to_owned(), "Cloudjumper & UN3H".to_owned()),
		),
	]);

	let analysis = analyze(&list, &count, &age, &meta, &covered(0));

	assert_eq!(analysis.undeclared.len(), 1);
	assert_eq!(analysis.matched, 0);
}

#[test]
fn an_entry_declared_after_what_the_count_covers_is_not_judged() {
	let list = vec![entry("declared-after", 4), entry("declared-before", 1)];
	let count = ListenCount::from([(id("declared-before"), play(50, "", ""))]);
	let age = Age::from([(id("declared-after"), 30), (id("declared-before"), 300)]);

	let analysis = analyze(&list, &count, &age, &Meta::new(), &covered(42));

	assert!(!analysis.median.contains_key(&4));
	assert!(!outlier_mbid(&analysis).contains(&id("declared-after")));
}

#[test]
fn a_rate_is_over_the_days_the_count_covers_not_over_the_whole_age() {
	let list = vec![entry("declared", 4)];
	let count = ListenCount::from([(id("declared"), play(60, "", ""))]);
	let age = Age::from([(id("declared"), 100)]);

	let covering = analyze(&list, &count, &age, &Meta::new(), &covered(40));
	let whole = analyze(&list, &count, &age, &Meta::new(), &covered(0));

	assert_eq!(covering.median.get(&4), Some(&1.0_f64));
	assert_eq!(whole.median.get(&4), Some(&0.6_f64));
}

#[test]
fn a_rate_is_over_the_days_the_count_saw_not_over_the_ones_no_dump_covered() {
	let list = vec![entry("declared", 4)];
	let count = ListenCount::from([(id("declared"), play(60, "", ""))]);
	let age = Age::from([(id("declared"), 100)]);

	let holed = analyze(
		&list,
		&count,
		&age,
		&Meta::new(),
		&Covered {
			ago: 0,
			gap: vec![Window { from: 50, to: 20 }],
		},
	);

	let whole = analyze(&list, &count, &age, &Meta::new(), &covered(0));

	assert_eq!(holed.median.get(&4), Some(&(60.0_f64 / 70.0_f64)));
	assert_eq!(whole.median.get(&4), Some(&0.6_f64));
}

fn outlier_mbid(analysis: &Analysis) -> Vec<Source> {
	analysis.outlier.iter().map(|each| each.mbid).collect()
}

fn undeclared_mbid(analysis: &Analysis) -> Vec<Source> {
	analysis.undeclared.iter().map(|each| each.mbid).collect()
}

fn sample_age(mbid: &[&str]) -> Age {
	mbid.iter().map(|name| (id(name), 100)).collect()
}
