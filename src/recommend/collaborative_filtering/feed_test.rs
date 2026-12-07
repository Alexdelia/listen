use std::sync::Arc;

use listen_agent::test_support::Answer;
use listen_clock::{Clock, test_support::Manual};

use crate::{
	declaration::Source,
	endpoint::{Endpoint, test_support::Local},
	recommend::{collaborative_filtering::feed, feed::Feed, skip::Skip},
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const SECOND: &str = "aaaaaaaa-c19d-4756-b697-20b8478b0c8c";
const THIRD: &str = "bbbbbbbb-c19d-4756-b697-20b8478b0c8c";

fn page(mbid_list: &[&str], total: usize) -> Answer {
	let entry = mbid_list
		.iter()
		.map(|mbid| {
			format!(r#"{{"recording_mbid":"{mbid}","score":1.5,"latest_listened_at":null}}"#)
		})
		.collect::<Vec<_>>()
		.join(",");

	Answer::new(
		200,
		format!(
			r#"{{"payload":{{"count":{count},"total_mbid_count":{total},"mbids":[{entry}]}}}}"#,
			count = mbid_list.len()
		)
		.as_bytes(),
	)
}

fn feed_on(local: &Local) -> impl Feed + use<> {
	let clock: Arc<dyn Clock> = Arc::<Manual>::clone(&local.clock);

	feed(
		"rob".to_owned(),
		local.agent.clone(),
		clock,
		Endpoint::pointed_at(local.server.origin()),
		Arc::clone(&local.limiter),
	)
}

fn drain(feed: &mut impl Feed) -> Vec<Source> {
	let mut seen = Vec::new();

	while let Some(recommendation) = feed.next(&Skip::default()).expect("a readable page") {
		seen.push(recommendation.mbid);
	}

	seen
}

#[test]
fn the_feed_asks_for_the_next_page_once_the_first_is_shown() {
	let local = Local::in_turn(vec![page(&[FIRST, SECOND], 3), page(&[THIRD], 3)]);

	let seen = drain(&mut feed_on(&local));

	assert_eq!(
		seen.iter().map(ToString::to_string).collect::<Vec<_>>(),
		[FIRST, SECOND, THIRD]
	);
	assert_eq!(
		local.server.path_list(),
		[
			"/1/cf/recommendation/user/rob/recording?count=50&offset=0",
			"/1/cf/recommendation/user/rob/recording?count=50&offset=2"
		]
	);
}

#[test]
fn the_feed_asks_nothing_before_it_is_read() {
	let local = Local::in_turn(vec![page(&[FIRST], 1)]);
	let mut feed = feed_on(&local);

	assert_eq!(local.server.path_list(), Vec::<String>::new());
	assert_eq!(drain(&mut feed).len(), 1);
}

#[test]
fn a_user_without_a_computed_recommendation_fails_the_read() {
	let local = Local::in_turn(vec![Answer::new(204, b"")]);

	let error = feed_on(&local)
		.next(&Skip::default())
		.err()
		.expect("a 204 is no recommendation");

	assert_eq!(error.to_string(), "no recommendation computed for rob");
}

#[test]
fn a_page_that_is_not_json_fails_the_read() {
	let local = Local::in_turn(vec![Answer::new(200, b"not json")]);

	let error = feed_on(&local)
		.next(&Skip::default())
		.err()
		.expect("a broken page is an error");

	assert_eq!(error.to_string(), "failed to parse recommendation");
}
