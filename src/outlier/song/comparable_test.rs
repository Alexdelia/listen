use crate::outlier::song::{comparable::Song, similarity::Match};

#[test]
fn join_phrase_still_matches() {
	let first = Song::new("Somebody That I Used to Know", "Gotye & Kimbra");
	let second = Song::new("Somebody That I Used to Know", "Gotye feat. Kimbra");

	assert_eq!(first.matches(&second), Some(Match::Exact));
}

#[test]
fn punctuation_and_case_ignored() {
	let first = Song::new("Do I Wanna Know?", "Arctic Monkeys");
	let second = Song::new("do i wanna know", "arctic monkeys");

	assert_eq!(first.matches(&second), Some(Match::Exact));
}

#[test]
fn different_title_does_not_match() {
	let first = Song::new("The Wolf", "SIAMES");
	let second = Song::new("The Fox", "SIAMES");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn different_artist_does_not_match() {
	let first = Song::new("Hurt", "Nine Inch Nails");
	let second = Song::new("Hurt", "Johnny Cash");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn empty_title_never_matches() {
	let first = Song::new("", "Arctic Monkeys");
	let second = Song::new("", "Arctic Monkeys");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn bracket_suffix_matches() {
	let first = Song::new("Nameless World (official video)", "Skip the Use");
	let second = Song::new("Nameless World", "Skip the Use");

	assert_eq!(first.matches(&second), Some(Match::Stripped));
	assert_eq!(second.matches(&first), Some(Match::Stripped));
}

#[test]
fn live_bracket_matches() {
	let first = Song::new("Angreifer", "Unlucky Morpheus");
	let second = Song::new(
		"Angreifer (LIVE 2022 at Zepp DiverCity)",
		"Unlucky Morpheus",
	);

	assert_eq!(first.matches(&second), Some(Match::Stripped));
}

#[test]
fn bracket_variant_matches_on_both_side() {
	let first = Song::new("Distortion World (Pokémon Platinum Arrangement)", "mewmore");
	let second = Song::new("Distortion World (Pokémon Platinum Remix)", "mewmore");

	assert_eq!(first.matches(&second), Some(Match::Stripped));
}

#[test]
fn version_suffix_word_matches() {
	let first = Song::new(
		"Everything will freeze ギターインスト編",
		"UNDEAD CORPORATION",
	);
	let second = Song::new("Everything Will Freeze", "UNDEAD CORPORATION");

	assert_eq!(first.matches(&second), Some(Match::Stripped));
}

#[test]
fn vip_edit_matches() {
	let first = Song::new("Vitality (VIP edit)", "Mittsies");
	let second = Song::new("Vitality", "Mittsies");

	assert_eq!(first.matches(&second), Some(Match::Stripped));
}

#[test]
fn remix_bracket_matches_original() {
	let first = Song::new("Empire of Steel (MASKED remix)", "Essenger feat. Scandroid");
	let second = Song::new("Empire of Steel", "Essenger & Scandroid");

	assert_eq!(first.matches(&second), Some(Match::Stripped));
}

#[test]
fn spaceless_artist_matches() {
	let first = Song::new(
		"Dear You (Higurashi Vocal Drum and Bass Remix)",
		"DJGenericname",
	);
	let second = Song::new("dear you", "dj genericname");

	assert_eq!(first.matches(&second), Some(Match::Stripped));
}

#[test]
fn transliterated_artist_is_not_compared_on_exact_title() {
	let first = Song::new("Stay Alive", "エミリア & 高橋李依");
	let second = Song::new("Stay Alive", "Emilia");

	assert_eq!(first.matches(&second), Some(Match::Exact));
}

#[test]
fn transliterated_artist_does_not_reach_through_stripped_title() {
	let first = Song::new("Bad Apple!! （Tetsuya Komuro Remix）", "小室哲哉 & のみこ");
	let second = Song::new("Bad Apple!!", "Mini Miku");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn artist_separator_variants_match() {
	let comma = Song::new("State Lines", "Hybrid Minds, Birdy");
	let ampersand = Song::new("State Lines", "Hybrid Minds & Birdy");
	assert_eq!(comma.matches(&ampersand), Some(Match::Exact));

	let with = Song::new("First Time", "Kygo with Ellie Goulding");
	let and = Song::new("First Time", "Kygo & Ellie Goulding");
	assert_eq!(with.matches(&and), Some(Match::Exact));

	let plus = Song::new("DARK SUN", "TOKYO ROSE + ALEX");
	let both = Song::new("DARK SUN", "TOKYO ROSE & ALEX");
	assert_eq!(plus.matches(&both), Some(Match::Exact));
}

#[test]
fn mid_title_bracket_is_part_of_the_title() {
	let first = Song::new("I (Can't) See You", "Wisp X");
	let second = Song::new("I See You", "MISSIO");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn leading_and_trailing_bracket_are_stripped() {
	let first = Song::new(
		"[C94] Instrumental Collection Vol.1 [Album XFD]",
		"Norowareta Night",
	);
	let second = Song::new("Instrumental Collection Vol.1", "Norowareta Night");

	assert_eq!(first.matches(&second), Some(Match::Stripped));
}

#[test]
fn same_title_different_cover_artist_does_not_match() {
	let first = Song::new("Bad Apple!!", "Alstroemeria Records");
	let second = Song::new("Bad Apple!!", "RichaadEB & Cristina Vee");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn same_piece_different_performer_does_not_match() {
	let first = Song::new("Gnossienne no. 1", "Pascal Rogé");
	let second = Song::new("Gnossienne no. 1", "Otto Tolonen");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn sequel_does_not_match() {
	let first = Song::new("Dreams Pt. II", "Lost Sky feat. Sara Skinner");
	let second = Song::new("Dreams", "Lost Sky");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn same_bracket_different_title_does_not_match() {
	let first = Song::new("Für Elise (Epic Trailer version)", "Hidden Citizens");
	let second = Song::new("Moonlight Sonata (Epic Trailer version)", "Hidden Citizens");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn distinct_version_suffix_stays_distinct() {
	let first = Song::new("Hacking to the Gate", "いとうかなこ");
	let second = Song::new("Hacking to the Gate -symphonic ver.-", "いとうかなこ");

	assert_eq!(first.matches(&second), None);
}

#[test]
fn a_song_without_an_artist_matches_on_its_title_alone() {
	let named = Song::new("Hurt", "Johnny Cash");
	let anonymous = Song::new("Hurt", "");

	assert_eq!(named.matches(&anonymous), Some(Match::Exact));
	assert_eq!(anonymous.matches(&named), Some(Match::Exact));
}
