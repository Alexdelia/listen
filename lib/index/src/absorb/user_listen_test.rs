use crate::{absorb::user_listen::summed, play};

fn sum(held: u32, delta: u32) -> u16 {
	let db = duckdb::Connection::open_in_memory().unwrap_or_else(|_| unreachable!());

	db.query_row(
		&format!(
			"select {plays}",
			plays = summed(&held.to_string(), &delta.to_string())
		),
		[],
		|row| row.get(0),
	)
	.unwrap_or_else(|e| unreachable!("{e}"))
}

#[test]
fn plays_the_index_holds_and_plays_a_dump_brings_add_up() {
	assert_eq!(sum(4, 2), 6);
	assert_eq!(sum(0, 3), 3);
	assert_eq!(sum(7, 0), 7);
}

#[test]
fn a_count_already_at_the_ceiling_stays_there_instead_of_overflowing() {
	assert_eq!(sum(u32::from(play::CEILING), 9), play::CEILING);
	assert_eq!(sum(u32::from(play::CEILING) - 1, 5), play::CEILING);
}
