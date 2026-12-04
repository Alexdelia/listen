use std::ops::ControlFlow;

use crate::recommend::{
	interact::interact,
	skip::Skip,
	stream::Stream,
	test_support::{canned, failing, recommended},
};

#[test]
fn every_recommendation_is_considered_in_the_order_the_stream_gives_it() {
	let mut stream = Stream::new(vec![canned(vec![recommended(1), recommended(2)])], false);
	let mut considered = Vec::new();

	interact(&mut stream, &mut Skip::default(), &mut |shown| {
		considered.push((shown.index, shown.recommendation.mbid.as_bytes()[0]));

		Ok(ControlFlow::Continue(()))
	})
	.unwrap();

	assert_eq!(considered, vec![(0, 1), (1, 2)]);
}

#[test]
fn a_break_stops_the_walk_before_the_next_recommendation() {
	let mut stream = Stream::new(
		vec![canned(vec![recommended(1), recommended(2), recommended(3)])],
		false,
	);
	let mut considered = 0_usize;

	interact(&mut stream, &mut Skip::default(), &mut |_shown| {
		considered += 1;

		Ok(if considered == 2 {
			ControlFlow::Break(())
		} else {
			ControlFlow::Continue(())
		})
	})
	.unwrap();

	assert_eq!(considered, 2);
}

#[test]
fn a_consideration_that_fails_stops_the_walk_with_its_error() {
	let mut stream = Stream::new(vec![canned(vec![recommended(1), recommended(2)])], false);
	let mut considered = 0_usize;

	let error = interact(&mut stream, &mut Skip::default(), &mut |_shown| {
		considered += 1;

		Err(miette::miette!("not this one"))
	})
	.unwrap_err();

	assert_eq!(error.to_string(), "not this one");
	assert_eq!(considered, 1);
}

#[test]
fn a_feed_that_fails_stops_the_walk_before_any_consideration() {
	let mut stream = Stream::new(vec![failing()], false);

	let error = interact(&mut stream, &mut Skip::default(), &mut |_shown| {
		Ok(ControlFlow::Continue(()))
	})
	.unwrap_err();

	assert_eq!(error.to_string(), "the feed failed");
}

#[test]
fn an_empty_stream_considers_nothing() {
	let mut stream = Stream::new(Vec::new(), false);

	interact(&mut stream, &mut Skip::default(), &mut |_shown| {
		Err(miette::miette!("nothing to consider"))
	})
	.unwrap();
}
