use crate::{
	format::genre_list::SEPARATOR,
	recommend::island::partition::name::{TOKEN_IN_NAME, distinct, name, over_represented, tally},
};

fn genre(token: &[&[&str]]) -> Vec<Vec<String>> {
	token
		.iter()
		.map(|token| token.iter().map(|token| (*token).to_string()).collect())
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
	let (library, tagged) = tally(genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged);

	assert_eq!(
		name.as_deref().map(|n| n.split(SEPARATOR).next()),
		Some(Some("touhou"))
	);
}

#[test]
fn a_token_seen_once_in_an_island_does_not_name_it() {
	let genre = genre(&[&["touhou", "rare"], &["touhou"], &["pop"]]);
	let (library, tagged) = tally(genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged).unwrap_or_default();

	assert!(!name.contains("rare"), "{name}");
}

#[test]
fn a_token_too_few_of_the_island_carry_does_not_name_it() {
	let mut token: Vec<&[&str]> = vec![&["quirk"], &["quirk"]];
	token.extend(std::iter::repeat_n::<&[&str]>(&["pop"], 58));
	let genre = genre(&token);
	let (library, tagged) = tally(genre.iter());

	let name = over_represented(&(0..60).collect::<Vec<_>>(), &genre, &library, tagged)
		.unwrap_or_default();

	assert!(!name.contains("quirk"), "{name}");
}

#[test]
fn an_island_with_no_tagged_file_has_no_name() {
	let genre = genre(&[&[], &[], &["pop"]]);
	let (library, tagged) = tally(genre.iter());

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
			"touhou".to_string(),
			"touhou".to_string(),
			"metal".to_string(),
			"touhou".to_string(),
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
	let (library, tagged) = tally(genre.iter());

	let name = over_represented(&[0, 1], &genre, &library, tagged).unwrap_or_default();

	assert_eq!(name.split(SEPARATOR).count(), TOKEN_IN_NAME);
}
