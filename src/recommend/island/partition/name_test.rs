use std::iter::repeat_n;

use crate::{
	format::genre_list::SEPARATOR,
	recommend::island::partition::name::{TOKEN_IN_NAME, distinct, name, over_represented, tally},
};

fn genre(row: &[&[&str]]) -> Vec<Vec<String>> {
	row.iter()
		.map(|tag_list| tag_list.iter().map(|tag| (*tag).to_owned()).collect())
		.collect()
}

#[test]
fn the_name_is_the_token_the_island_has_more_of_than_the_library() {
	let genre = genre(&[
		&["electronic", "touhou"],
		&["electronic", "touhou"],
		&["electronic"],
		&["electronic"],
		&["electronic"],
		&["electronic"],
	]);
	let (library, tagged) = tally(&mut genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged);

	assert_eq!(
		name.as_deref().map(|n| n.split(SEPARATOR).next()),
		Some(Some("touhou"))
	);
}

#[test]
fn a_token_seen_once_in_an_island_does_not_name_it() {
	let genre = genre(&[&["touhou", "rare"], &["touhou"], &["pop"]]);
	let (library, tagged) = tally(&mut genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged).unwrap_or_default();

	assert!(!name.contains("rare"), "{name}");
}

#[test]
fn a_token_too_few_of_the_island_carry_does_not_name_it() {
	let mut token: Vec<&[&str]> = vec![&["quirk"], &["quirk"]];
	token.extend(repeat_n::<&[&str]>(&["pop"], 58));
	let genre = genre(&token);
	let (library, tagged) = tally(&mut genre.iter());

	let name = over_represented(&(0..60).collect::<Vec<_>>(), &genre, &library, tagged)
		.unwrap_or_default();

	assert!(!name.contains("quirk"), "{name}");
}

#[test]
fn an_island_with_no_tagged_file_has_no_name() {
	let genre = genre(&[&[], &[], &["pop"]]);
	let (library, tagged) = tally(&mut genre.iter());

	assert!(over_represented(&[0, 1], &genre, &library, tagged).is_none());
}

#[test]
fn a_nameless_island_falls_back_to_its_ordinal() {
	assert_eq!(name(&[], &[vec![], vec![]]), vec!["island 0", "island 1"]);
}

#[test]
fn two_islands_never_share_a_name() {
	assert_eq!(
		distinct(vec![
			"touhou".to_owned(),
			"touhou".to_owned(),
			"metal".to_owned(),
			"touhou".to_owned(),
		]),
		vec!["touhou", "touhou 2", "metal", "touhou 3"]
	);
}

#[test]
fn at_most_three_tokens_make_a_name() {
	let genre = genre(&[
		&["a", "b", "c", "d", "e"],
		&["a", "b", "c", "d", "e"],
		&["z"],
	]);
	let (library, tagged) = tally(&mut genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged).unwrap_or_default();

	assert_eq!(name.split(SEPARATOR).count(), TOKEN_IN_NAME);
}

#[test]
fn an_island_where_no_token_is_common_enough_has_no_name() {
	let mut token: Vec<Vec<String>> = vec![vec!["quirk".to_owned()]; 2];
	token.extend((0..58_u8).map(|index| vec![format!("solo{index}")]));
	let (library, tagged) = tally(&mut token.iter());

	let name = over_represented(&(0..60).collect::<Vec<_>>(), &token, &library, tagged);

	assert!(name.is_none());
}

#[test]
fn tokens_rank_by_how_much_the_island_has_more_of_them_than_the_library() {
	let genre = genre(&[&["x", "y"], &["x", "y"], &["y"], &["y"], &["z"], &["z"]]);
	let (library, tagged) = tally(&mut genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged);

	assert_eq!(name, Some(format!("x{SEPARATOR}y")));
}

#[test]
fn equally_over_represented_tokens_rank_alphabetically() {
	let genre = genre(&[&["b", "a"], &["b", "a"], &["c"], &["c"]]);
	let (library, tagged) = tally(&mut genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged);

	assert_eq!(name, Some(format!("a{SEPARATOR}b")));
}

#[test]
fn every_island_gets_a_name_of_its_own() {
	let genre = genre(&[
		&["touhou", "x"],
		&["touhou", "x"],
		&["metal", "y"],
		&["metal", "y"],
		&["pop"],
		&["pop"],
	]);

	let name = name(&genre, &[vec![0, 1], vec![2, 3], vec![4, 5], vec![]]);

	assert_eq!(
		name,
		vec![
			format!("touhou{SEPARATOR}x"),
			format!("metal{SEPARATOR}y"),
			"pop".to_owned(),
			"island 3".to_owned(),
		]
	);
}

#[test]
fn a_member_with_no_genre_row_counts_for_nothing() {
	let genre = genre(&[&["touhou"], &["touhou"]]);
	let (library, tagged) = tally(&mut genre.iter());

	let name = over_represented(&[0, 1, 7], &genre, &library, tagged);

	assert_eq!(name, Some("touhou".to_owned()));
}

#[test]
fn tally_counts_each_token_and_each_tagged_file() {
	let genre = genre(&[&["a", "b"], &[], &["a"]]);
	let (count, tagged) = tally(&mut genre.iter());

	assert_eq!(tagged, 2);
	assert_eq!(count.get("a"), Some(&2));
	assert_eq!(count.get("b"), Some(&1));
	assert_eq!(count.len(), 2);
}
