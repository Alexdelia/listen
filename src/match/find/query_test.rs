use crate::r#match::find::query::build;

fn owned(list: &[&str]) -> Vec<String> {
	list.iter().map(|each| (*each).to_owned()).collect()
}

#[test]
fn a_latin_title_is_searched_with_its_artist_then_alone() {
	assert_eq!(
		build(&owned(&["Bad Apple!!"]), &[owned(&["Ateam"])]),
		["Ateam Bad Apple!!", "Bad Apple!!"]
	);
}

#[test]
fn latin_forms_come_first_and_at_most_five_queries_are_kept() {
	assert_eq!(
		build(
			&owned(&["\u{3055}\u{304f}\u{3089}", "sakura", "flower"]),
			&[owned(&["\u{3044}\u{304d}\u{3082}\u{306e}", "ikimono"])]
		),
		[
			"ikimono sakura",
			"\u{3044}\u{304d}\u{3082}\u{306e} \u{3055}\u{304f}\u{3089}",
			"ikimono \u{3055}\u{304f}\u{3089}",
			"\u{3044}\u{304d}\u{3082}\u{306e} sakura",
			"sakura"
		]
	);
}

#[test]
fn forms_without_latin_fall_back_to_their_first() {
	assert_eq!(
		build(
			&owned(&["\u{3055}\u{304f}\u{3089}"]),
			&[owned(&["\u{3044}\u{304d}\u{3082}\u{306e}"])]
		),
		["\u{3044}\u{304d}\u{3082}\u{306e} \u{3055}\u{304f}\u{3089}"]
	);
}

#[test]
fn a_title_without_artist_is_searched_alone() {
	assert_eq!(build(&owned(&["sakura"]), &[]), ["sakura"]);
}

#[test]
fn no_title_builds_no_query() {
	assert_eq!(build(&[], &[owned(&["Ateam"])]), Vec::<String>::new());
}
