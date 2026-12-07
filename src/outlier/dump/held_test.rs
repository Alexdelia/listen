use crate::{
	declaration::Source,
	outlier::{
		dump::{
			held::{Carried, Held},
			test_support::{Bench, DUMP, LATEST, MBID, NEWER, held},
		},
		fetch::{Listen, ListenCount},
	},
};

fn listened(mbid: Source) -> ListenCount {
	ListenCount::from([(
		mbid,
		Listen {
			artist: "UNDEAD CORPORATION".to_owned(),
			count: 1,
			track: "Fairy Dance".to_owned(),
		},
	)])
}

#[test]
fn counts_read_before_an_incremental_was_folded_carry_on_from_the_dump_they_came_from() {
	assert_eq!(held().reach(), DUMP);

	let folded = Held {
		reached: NEWER.to_owned(),
		..held()
	};

	assert_eq!(folded.reach(), NEWER);
}

#[test]
fn how_far_the_counts_reach_is_the_dump_they_stop_at_not_the_last_listen_they_hold() {
	let quiet = Held {
		reached: LATEST.to_owned(),
		..held()
	};

	assert_eq!(quiet.reached_at(), 1_787_356_802);
}

#[test]
fn counts_stopping_at_a_stamp_that_cannot_be_read_fall_back_to_the_last_listen_they_hold() {
	let unreadable = Held {
		reached: "listen".to_owned(),
		..held()
	};

	assert_eq!(unreadable.reached_at(), 1_783_814_404);
}

#[test]
fn how_long_ago_the_counts_stop_is_read_off_the_clock_given() {
	let bench = Bench::new("dump_held_ago");

	assert_eq!(held().ago(&bench.clock).unwrap(), 3);
}

#[test]
fn a_recording_both_counted_and_folded_is_one_recording() {
	let mbid: Source = MBID.parse().unwrap();
	let both = Held {
		count: listened(mbid),
		fold: Some(
			listened(mbid)
				.into_iter()
				.chain(listened(Source::from_u128(9)))
				.collect(),
		),
		..held()
	};

	assert_eq!(both.recording(), 2);
}

#[test]
fn counts_of_a_dump_with_nothing_folded_carry_the_dump_as_their_reach() {
	let carried = Carried::of(DUMP);

	assert_eq!(carried.reached, DUMP);
	assert_eq!(carried.through, None);
	assert!(carried.fold.is_empty());
}
