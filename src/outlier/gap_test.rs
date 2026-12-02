use listen_index::own::Gap;

use crate::outlier::gap::{Covered, Window, covered, seconds};

fn window(from: u64, to: u64) -> Window {
	Window { from, to }
}

#[test]
fn a_hole_inside_what_the_count_covers_is_not_days_the_entry_was_listened_over() {
	let covered = Covered {
		ago: 3,
		gap: vec![window(41, 30)],
	};

	assert_eq!(covered.days(100), 100 - 3 - 11);
}

#[test]
fn a_hole_older_than_the_entry_never_shortens_it() {
	let covered = Covered {
		ago: 3,
		gap: vec![window(41, 30)],
	};

	assert_eq!(covered.days(20), 20 - 3);
}

#[test]
fn an_entry_declared_inside_the_hole_only_loses_the_part_it_lived_through() {
	let covered = Covered {
		ago: 3,
		gap: vec![window(41, 30)],
	};

	assert_eq!(covered.days(35), 35 - 3 - 5);
}

#[test]
fn a_hole_past_what_the_count_reaches_is_already_out_of_the_window() {
	let covered = Covered {
		ago: 30,
		gap: vec![window(20, 10)],
	};

	assert_eq!(covered.days(100), 100 - 30);
}

#[test]
fn every_hole_together_is_what_the_count_never_saw() {
	let covered = Covered {
		ago: 3,
		gap: vec![window(41, 30), window(20, 18)],
	};

	assert_eq!(covered.days(100), 100 - 3 - 13);
}

#[test]
fn a_timestamp_is_read_with_or_without_the_offset_it_carries() {
	assert_eq!(
		seconds("2026-07-12 00:00:04.001868+00:00"),
		Some(1_783_814_404)
	);
	assert_eq!(seconds("2026-07-12 00:00:04"), Some(1_783_814_404));
	assert_eq!(seconds("listen"), None);
}

#[test]
fn a_window_that_cannot_be_read_leaves_the_others_standing() {
	let gap = [
		Gap {
			from: "listen".to_string(),
			to: "2026-07-23 00:00:03.690928+00:00".to_string(),
		},
		Gap {
			from: "2026-07-12 00:00:04.001868+00:00".to_string(),
			to: "2026-07-23 00:00:03.690928+00:00".to_string(),
		},
	];

	let covered = covered(0, &gap).unwrap_or_else(|_| unreachable!());

	assert_eq!(covered.gap.len(), 1);
	assert_eq!(covered.gap[0].days(), 11);
}
