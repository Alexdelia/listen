use console::strip_ansi_codes;
use listen_index::own::Fold;

use crate::outlier::{
	dump::{
		Held,
		fold::absorbed,
		held::Carried,
		kept::{Kept, Rescan, kept, told},
		test_support::{DUMP, LATEST, MBID, NEWER, THROUGH, fold, held},
	},
	fetch::{Listen, ListenCount},
};

const UNREADABLE: &str = "END_TIMESTAMP";

fn cached_dump(kept: Kept) -> Option<String> {
	match kept {
		Kept::Cached(held) => Some(held.dump),
		Kept::Rescan(_) => None,
	}
}

fn carried(kept: Kept) -> Option<Carried> {
	if let Kept::Rescan(Rescan::Carried(carried)) = kept {
		return Some(carried);
	}

	None
}

fn wedged() -> Held {
	let mut wedged = held();
	absorbed(&mut wedged, fold(LATEST, 7, Vec::new()));
	wedged.reached = UNREADABLE.to_owned();

	wedged
}

fn told_text(rescan: Rescan) -> (bool, String) {
	let mut out = Vec::new();
	let carried = told(&mut out, rescan).unwrap();

	(
		carried.is_some(),
		strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned(),
	)
}

#[test]
fn what_was_read_off_the_dump_that_is_still_unpacked_is_read_again_from_the_cache() {
	assert_eq!(
		cached_dump(kept(Some(held()), Some(DUMP), false)),
		Some(DUMP.into())
	);
}

#[test]
fn a_newer_unpacked_dump_is_read_rather_than_what_the_cache_holds() {
	assert!(cached_dump(kept(Some(held()), Some(NEWER), false)).is_none());
}

#[test]
fn a_refresh_reads_the_unpacked_dump_again() {
	assert!(cached_dump(kept(Some(held()), Some(DUMP), true)).is_none());
}

#[test]
fn a_refresh_reads_the_dump_again_without_dropping_what_was_folded_onto_it() {
	let mut folded = held();
	absorbed(&mut folded, fold(LATEST, 7, Vec::new()));

	let refreshed = carried(kept(Some(folded), Some(DUMP), true)).unwrap();

	assert_eq!(refreshed.reached, LATEST);
	assert_eq!(
		refreshed
			.fold
			.get(&MBID.parse().unwrap_or_default())
			.map(|listen| listen.count),
		Some(7)
	);
}

#[test]
fn an_incremental_that_added_no_play_still_leaves_the_dump_and_the_fold_apart() {
	let mut quiet = held();
	absorbed(
		&mut quiet,
		Fold {
			covered: 0,
			gap: Vec::new(),
			play: Vec::new(),
			reached: LATEST.to_owned(),
			through: THROUGH,
		},
	);

	assert_eq!(quiet.reach(), LATEST);

	let refreshed = carried(kept(Some(quiet), Some(DUMP), true)).unwrap();

	assert_eq!(refreshed.reached, LATEST);
	assert_eq!(refreshed.through, Some(THROUGH));
}

#[test]
fn a_refresh_clears_counts_stopped_at_a_stamp_no_dump_can_be_held_against() {
	let stuck = wedged();

	assert!(!stuck.foldable());
	assert!(carried(kept(Some(stuck), Some(DUMP), true)).is_none());
}

#[test]
fn a_cache_written_before_the_fold_was_kept_apart_is_read_from_the_dump_up_again() {
	let merged = Held {
		count: ListenCount::from([(
			MBID.parse().unwrap_or_default(),
			Listen {
				artist: String::new(),
				count: 47,
				track: String::new(),
			},
		)]),
		fold: None,
		reached: LATEST.to_owned(),
		..held()
	};

	assert!(carried(kept(Some(merged), Some(DUMP), true)).is_none());
}

#[test]
fn an_unpacked_dump_the_counts_never_came_from_is_read_as_that_and_nothing_else() {
	let merged = Held {
		fold: None,
		reached: LATEST.to_owned(),
		..held()
	};

	assert!(matches!(
		kept(Some(merged), Some(NEWER), false),
		Kept::Rescan(Rescan::Another(unpacked)) if unpacked == NEWER
	));
}

#[test]
fn a_refresh_of_a_cache_that_cannot_tell_its_fold_apart_is_read_as_that() {
	let merged = Held {
		fold: None,
		reached: LATEST.to_owned(),
		..held()
	};

	assert!(matches!(
		kept(Some(merged), Some(DUMP), true),
		Kept::Rescan(Rescan::Merged)
	));
}

#[test]
fn a_refresh_of_counts_stopped_at_an_unreadable_stamp_says_where_they_stopped() {
	assert!(matches!(
		kept(Some(wedged()), Some(DUMP), true),
		Kept::Rescan(Rescan::Stuck(reached)) if reached == UNREADABLE
	));
}

#[test]
fn a_newer_dump_is_a_baseline_of_its_own_with_nothing_folded_onto_it_yet() {
	let mut folded = held();
	absorbed(&mut folded, fold(LATEST, 7, Vec::new()));

	assert!(carried(kept(Some(folded), Some(NEWER), false)).is_none());
}

#[test]
fn a_discarded_dump_leaves_the_cache_as_the_only_thing_it_was_read_into() {
	assert_eq!(
		cached_dump(kept(Some(held()), None, false)),
		Some(DUMP.into())
	);
	assert_eq!(
		cached_dump(kept(Some(held()), None, true)),
		Some(DUMP.into())
	);
}

#[test]
fn nothing_cached_is_nothing_to_keep() {
	assert!(cached_dump(kept(None, Some(DUMP), false)).is_none());
	assert!(cached_dump(kept(None, None, false)).is_none());
	assert!(carried(kept(None, Some(DUMP), true)).is_none());
}

#[test]
fn a_fresh_read_is_told_nothing_and_carries_nothing() {
	assert_eq!(told_text(Rescan::Fresh), (false, String::new()));
}

#[test]
fn a_carried_fold_is_handed_on_silently() {
	assert_eq!(
		told_text(Rescan::Carried(Carried::of(DUMP))),
		(true, String::new())
	);
}

#[test]
fn another_dump_merged_counts_and_a_stuck_reach_are_each_said() {
	let (another, another_said) = told_text(Rescan::Another(NEWER.to_owned()));
	let (merged, merged_said) = told_text(Rescan::Merged);
	let (stuck, stuck_said) = told_text(Rescan::Stuck(UNREADABLE.to_owned()));

	assert!(!another && !merged && !stuck);
	assert!(another_said.contains(NEWER));
	assert!(merged_said.starts_with("the cached count cannot tell"));
	assert!(stuck_said.contains(UNREADABLE));
}
