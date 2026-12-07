use jiff::civil::Date;
use miette::miette;

use crate::{
	declaration::Source,
	recommend::{
		feed::Feed,
		recommendation::{Origin, Recommendation},
		skip::Skip,
		stream::Stream,
		test_support::canned,
		trace::collect::{Pick, collect},
	},
};

struct Failing;

impl Feed for Failing {
	fn next(&mut self, _skip: &Skip) -> miette::Result<Option<Recommendation>> {
		Err(miette!("the feed broke"))
	}
}

fn weekly(nibble: u8) -> Recommendation {
	Recommendation {
		mbid: Source::from_bytes([nibble; 16]),
		origin: Origin::WeeklyExploration {
			week: Date::constant(1970, 1, 1),
			position: nibble.into(),
		},
	}
}

fn traced(feed: Vec<Vec<u8>>, limit: usize) -> Vec<Pick> {
	let mut stream = Stream::new(
		feed.into_iter()
			.map(|nibble| canned(nibble.into_iter().map(weekly).collect()))
			.collect(),
		false,
	);

	collect(&mut stream, &mut Skip::default(), limit).unwrap_or_default()
}

#[test]
fn the_trace_stops_at_the_limit() {
	assert_eq!(traced(vec![vec![1, 2, 3, 4, 5]], 3).len(), 3);
}

#[test]
fn a_limit_of_zero_traces_nothing() {
	assert!(traced(vec![vec![1, 2]], 0).is_empty());
}

#[test]
fn the_trace_keeps_the_order_an_interactive_run_would_show() {
	let mbid: Vec<u8> = traced(vec![vec![1, 2], vec![4, 5]], 10)
		.iter()
		.map(|pick| pick.recommendation.mbid.as_bytes()[0])
		.collect();

	assert_eq!(mbid, vec![1, 4, 2, 5]);
}

#[test]
fn a_pick_carries_the_turn_of_the_feed_it_came_from() {
	let turn: Vec<usize> = traced(vec![vec![1, 2], vec![4, 5]], 10)
		.iter()
		.map(|pick| pick.turn)
		.collect();

	assert_eq!(turn, vec![0, 1, 0, 1]);
}

#[test]
fn a_feed_that_fails_fails_the_trace() {
	let mut stream = Stream::new(vec![Box::new(Failing)], false);

	let error = collect(&mut stream, &mut Skip::default(), 3)
		.err()
		.expect("a failing feed");

	assert_eq!(error.to_string(), "the feed broke");
}
