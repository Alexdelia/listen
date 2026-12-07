use crate::{
	build::{
		own::{self, Listener, coverage, separated},
		test_support::{DECLARED, OWN, nobody_declared, scanned, two_listeners_alike, whole},
	},
	test_support::{clock::fixed, refusing::Refusing, said::said, scratch},
};

const KNOWN: u32 = 7;

#[test]
fn the_runner_of_the_library_is_separated_from_a_mere_fan() {
	assert!(separated(815, 426, 1019));
}

#[test]
fn a_thin_lead_is_not_separation() {
	assert!(!separated(600, 590, 1019));
}

#[test]
fn covering_little_of_the_library_is_not_separation_however_big_the_lead() {
	assert!(!separated(100, 1, 1019));
}

#[test]
fn a_lone_listener_covering_the_library_is_separated() {
	assert!(separated(1019, 0, 1019));
}

#[test]
fn coverage_is_a_percentage_of_what_is_declared() {
	assert_eq!(coverage(815, 1019), 79);
	assert_eq!(coverage(1019, 1019), 100);
}

#[test]
fn an_empty_declaration_cannot_divide_by_zero() {
	assert_eq!(coverage(0, 0), 0);
}

#[test]
fn a_lead_too_large_to_scale_saturates_instead_of_overflowing() {
	assert_eq!(coverage(i64::MAX, 1), i64::MAX);
	assert!(separated(i64::MAX, 1, 1));
}

#[test]
fn a_listener_the_dump_names_is_the_own_one_and_the_declaration_is_not_read() {
	let dir = scratch::of("own", "named");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &nobody_declared(&dir));
	let mut out = Vec::new();
	let named = Listener {
		known: None,
		named: Some(KNOWN),
	};

	let own = own::of(&scan, &library, DECLARED, named, &mut out).unwrap();

	assert_eq!(own, KNOWN);
	assert_eq!(
		said(&out),
		"own listenbrainz user 7: what the listens dump names\n"
	);
}

#[test]
fn the_listener_whose_plays_cover_the_declaration_alone_is_the_own_one() {
	let dir = scratch::of("own", "singled");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));
	let mut out = Vec::new();
	let unknown = Listener {
		known: Some(KNOWN),
		named: None,
	};

	let own = own::of(&scan, &library, DECLARED, unknown, &mut out).unwrap();

	assert_eq!(own, OWN);
	assert_eq!(
		said(&out),
		"own listenbrainz user 1: 100% of declared library, runner up 6\n"
	);
}

#[test]
fn a_tie_falls_back_on_the_own_listener_a_previous_build_knew() {
	let dir = scratch::of("own", "known");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &two_listeners_alike(&dir));
	let mut out = Vec::new();
	let known = Listener {
		known: Some(KNOWN),
		named: None,
	};

	let own = own::of(&scan, &library, DECLARED, known, &mut out).unwrap();

	assert_eq!(own, KNOWN);
	assert_eq!(
		said(&out),
		"declaration no longer singles out a listener, keeping known own user 7\n"
	);
}

#[test]
fn a_tie_with_no_known_listener_says_who_tied_and_what_it_costs() {
	let dir = scratch::of("own", "ambiguous");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &two_listeners_alike(&dir));
	let unknown = Listener {
		known: None,
		named: None,
	};

	let failure = own::of(&scan, &library, DECLARED, unknown, &mut Vec::new()).unwrap_err();

	assert!(
		failure
			.to_string()
			.contains("has 10 declared recording, next one 10"),
		"{failure}"
	);
	assert_eq!(
		failure.help().map(|help| help.to_string()),
		Some(
			"the index must exclude your own listen, else it recommends what you declared"
				.to_owned()
		)
	);
}

#[test]
fn a_declaration_nobody_played_says_the_dump_may_be_incomplete() {
	let dir = scratch::of("own", "overlap");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &nobody_declared(&dir));
	let unknown = Listener {
		known: Some(KNOWN),
		named: None,
	};

	let failure = own::of(&scan, &library, DECLARED, unknown, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		"no listener in the dump has played any declared recording"
	);
	assert_eq!(
		failure.help().map(|help| help.to_string()),
		Some("the dump may be incomplete, check that every parquet shard extracted".to_owned())
	);
}

#[test]
fn a_writer_refusing_to_say_how_the_own_listener_was_found_stops_the_pool_from_being_cut() {
	let dir = scratch::of("own", "refused");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &two_listeners_alike(&dir));
	let named = Listener {
		known: Some(KNOWN),
		named: Some(OWN),
	};
	let tied = Listener {
		known: Some(KNOWN),
		named: None,
	};

	for (listener, word) in [
		(named, "what the listens dump names"),
		(tied, "keeping known"),
	] {
		let failure = own::of(
			&scan,
			&library,
			DECLARED,
			listener,
			&mut Refusing::to_say(word),
		)
		.unwrap_err();

		assert_eq!(failure.to_string(), format!("refused to say {word}"));
	}
}

#[test]
fn a_writer_refusing_to_say_who_leads_stops_the_pool_from_being_cut() {
	let dir = scratch::of("own", "refused_lead");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));
	let unknown = Listener {
		known: None,
		named: None,
	};

	let failure = own::of(
		&scan,
		&library,
		DECLARED,
		unknown,
		&mut Refusing::to_say("runner up"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say runner up");
}

#[test]
fn a_declaration_that_was_never_made_cannot_single_out_an_owner() {
	let dir = scratch::of("own", "undeclared");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));
	scan.with(|db| db.execute_batch("drop table seed")).unwrap();
	let unknown = Listener {
		known: None,
		named: None,
	};

	let failure = own::of(&scan, &library, DECLARED, unknown, &mut Vec::new()).unwrap_err();

	assert!(format!("{failure:?}").contains("seed"), "{failure:?}");
}
