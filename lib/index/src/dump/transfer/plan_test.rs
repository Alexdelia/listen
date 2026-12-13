use super::plan::{Shape, split};

const SMALL: Shape = Shape {
	checkpoint: 2,
	chunk: 3,
	min_part: 10,
	part_max: 3,
};

#[test]
fn an_empty_archive_holds_no_part() {
	assert_eq!(split(0, SMALL), []);
}

#[test]
fn an_archive_under_the_minimum_part_is_one_part() {
	let span_list = split(9, SMALL);

	assert_eq!(span_list.len(), 1);
	assert_eq!(span_list.first(), Some(&(0..9)));
}

#[test]
fn an_archive_is_split_evenly_up_to_the_part_maximum() {
	assert_eq!(split(25, SMALL), [0..9, 9..18, 18..25]);
}

#[test]
fn no_more_parts_than_the_maximum() {
	let shape = Shape {
		chunk: 3,
		min_part: 1,
		part_max: 3,
		..SMALL
	};

	assert_eq!(split(10, shape), [0..4, 4..8, 8..10]);
}

#[test]
fn every_byte_of_the_archive_belongs_to_one_part() {
	let span_list = split(1_000, SMALL);

	assert_eq!(span_list.first().map(|span| span.start), Some(0));
	assert_eq!(span_list.last().map(|span| span.end), Some(1_000));
	assert!(
		span_list
			.windows(2)
			.all(|pair| matches!(pair, [left, right] if left.end == right.start))
	);
}
