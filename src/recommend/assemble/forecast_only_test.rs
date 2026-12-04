use console::strip_ansi_codes;

use crate::{
	args::{IslandArg, RecommendSource},
	recommend::{
		assemble::forecast_only::forecast_only,
		feed::Report,
		mode::Mode,
		test_support::{Ground, plain_arg, request},
	},
	world::test_support::{Refusing, in_memory},
};

const TRACE: Mode = Mode::Trace { limit: 5 };

fn backtest() -> IslandArg {
	IslandArg {
		backtest: true,
		..plain_arg()
	}
}

#[test]
fn a_forecast_source_feeds_the_forecast_of_the_index_as_it_stands() {
	let ground = Ground::new("forecast_only_standing");
	ground.standing_index();
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let built = forecast_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
	)
	.unwrap()
	.unwrap();

	assert_eq!(built.fed.len(), 1);
	assert!(matches!(built.fed[0].report, Report::Forecast(_)));
	assert_eq!(built.local.unwrap().index.meta.built, "2026-08-15");
}

#[test]
fn a_backtest_prints_how_the_forecast_fared_and_feeds_nothing() {
	let ground = Ground::new("forecast_only_backtest");
	ground.standing_index();
	let (mut world, heard) = in_memory();
	let arg = backtest();

	let built = forecast_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
	)
	.unwrap();

	assert!(built.is_none());
	assert!(
		strip_ansi_codes(&heard.out.text())
			.starts_with("0 rated picks  spearman 0.00  uncalibrated, 0 rated picks\n"),
		"{}",
		heard.out.text()
	);
}

#[test]
fn a_backtest_the_out_refuses_fails_with_the_writer() {
	let ground = Ground::new("forecast_only_backtest_refused");
	ground.standing_index();
	let (mut world, _heard) = in_memory();
	world.out = Box::new(Refusing);
	let arg = backtest();

	let error = forecast_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_forecast_source_given_a_target_is_refused_before_the_index_is_opened() {
	let ground = Ground::new("forecast_only_targeted");
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let error = forecast_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, Some("alexdelia")),
		TRACE,
	)
	.err()
	.unwrap();

	assert_eq!(
		error.to_string(),
		"source forecast takes no target, got alexdelia"
	);
}

#[test]
fn a_forecast_source_without_an_index_to_read_says_how_to_build_one() {
	let ground = Ground::new("forecast_only_unindexed");
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let error = forecast_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "no index ready to read as it stands");
}

#[test]
fn an_index_the_forecast_cannot_be_read_from_stops_the_run() {
	let ground = Ground::new("forecast_only_bare");
	ground.bare_index();
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let result = forecast_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
	);

	assert!(result.is_err());
}

#[test]
fn an_index_the_backtest_cannot_be_read_from_stops_the_run() {
	let ground = Ground::new("forecast_only_backtest_bare");
	ground.bare_index();
	let (mut world, _heard) = in_memory();
	let arg = backtest();

	let result = forecast_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
	);

	assert!(result.is_err());
}
