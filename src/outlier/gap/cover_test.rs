use crate::outlier::gap::{Covered, Window};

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
fn a_window_lasts_the_days_between_its_two_ends() {
	assert_eq!(window(41, 30).days(), 11);
	assert_eq!(window(30, 41).days(), 0);
}
