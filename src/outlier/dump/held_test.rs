use crate::outlier::dump::{
	held::Held,
	test_support::{DUMP, LATEST, NEWER, held},
};

#[test]
fn counts_read_before_an_incremental_was_folded_carry_on_from_the_dump_they_came_from() {
	assert_eq!(held().reach(), DUMP);

	let folded = Held {
		reached: NEWER.to_string(),
		..held()
	};

	assert_eq!(folded.reach(), NEWER);
}

#[test]
fn how_far_the_counts_reach_is_the_dump_they_stop_at_not_the_last_listen_they_hold() {
	let quiet = Held {
		reached: LATEST.to_string(),
		..held()
	};

	assert_eq!(quiet.reached_at(), 1_787_356_802);
}

#[test]
fn counts_stopping_at_a_stamp_that_cannot_be_read_fall_back_to_the_last_listen_they_hold() {
	let unreadable = Held {
		reached: "listen".to_string(),
		..held()
	};

	assert_eq!(unreadable.reached_at(), 1_783_814_404);
}
