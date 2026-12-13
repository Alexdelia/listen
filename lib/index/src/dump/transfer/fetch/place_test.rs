use std::fs;

use crate::test_support::scratch;

use super::{super::part::of, place::held};

#[test]
fn the_bytes_already_on_disk_are_where_the_bar_starts() {
	let dir = scratch::of("transfer_place", "held");
	let archive = dir.join("a.tar");
	let part_list = of(&archive, &[0..9, 9..18]);

	fs::write(&part_list[0].path, b"0123").unwrap();
	fs::write(&part_list[1].path, b"456789").unwrap();

	assert_eq!(held(&part_list), 10);
}
