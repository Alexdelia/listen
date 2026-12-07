use listen_process::{Call, test_support::Script};

use crate::r#match::{
	find::search::search,
	test_support::{failed, printed},
};

fn owned(list: &[&str]) -> Vec<String> {
	list.iter().map(|each| (*each).to_owned()).collect()
}

#[test]
fn yt_dlp_lists_four_ids_off_the_songs_tab_with_the_query_percent_encoded() {
	let script = Script::new(vec![printed("abc\n")]);

	assert_eq!(
		search(&script, &owned(&["a b&c\u{e9}-_.~"])).expect("a search"),
		["abc"]
	);

	assert_eq!(
		script.calls(),
		[Call::new("yt-dlp").argument_list([
			"--flat-playlist",
			"--no-warnings",
			"--playlist-end",
			"4",
			"--print",
			"%(id)s",
			"https://music.youtube.com/search?q=a%20b%26c%C3%A9-_.~&sp=EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D",
		])]
	);
}

#[test]
fn ids_found_twice_or_blank_are_kept_once() {
	let script = Script::new(vec![printed("a\n\n b \n"), printed("b\nc\n")]);

	assert_eq!(
		search(&script, &owned(&["one", "two"])).expect("a search"),
		["a", "b", "c"]
	);
}

#[test]
fn queries_stop_once_eight_candidates_are_reached() {
	let script = Script::new(vec![
		printed("1\n2\n3\n4\n5\n"),
		printed("6\n7\n8\n9\n10\n"),
	]);

	assert_eq!(
		search(&script, &owned(&["one", "two", "three"])).expect("a search"),
		["1", "2", "3", "4", "5", "6", "7", "8"]
	);
	assert_eq!(script.calls().len(), 2);
}

#[test]
fn a_failing_search_says_its_query_and_what_yt_dlp_wrote() {
	let error =
		search(&Script::new(vec![failed("boom")]), &owned(&["one"])).expect_err("a failing search");

	assert_eq!(error.to_string(), "yt-dlp failed to search one\nboom");
}

#[test]
fn a_yt_dlp_that_cannot_run_is_an_error() {
	let error = search(&Script::new(Vec::new()), &owned(&["one"])).expect_err("no reply");

	assert_eq!(error.to_string(), "failed to execute yt-dlp");
}
