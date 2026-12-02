use std::collections::HashSet;

use crate::tag_suggestion::vocabulary::names;

#[test]
fn the_genre_list_is_read_one_lowercased_name_per_line() {
	let names = names("Vaporwave\n\n  city pop \nJ-Core\n");

	assert_eq!(
		names,
		HashSet::from(["vaporwave", "city pop", "j-core"].map(str::to_string))
	);
}
