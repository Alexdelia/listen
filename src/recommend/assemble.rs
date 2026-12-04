use std::{path::Path, sync::Arc};

use async_std::task::block_on;

use crate::{
	args::{IslandArg, RecommendSort, RecommendSource},
	endpoint::{Endpoint, Remote},
	meta_brainz::limiter,
};

use super::{
	collaborative_filtering,
	feed::{self, Fed},
	forecast, island, listen_count,
	local::{self, Local},
	mode::Mode,
	request::Request,
	selection,
	target::Target,
	weekly,
};

pub(super) struct Built {
	pub fed: Vec<Fed>,
	pub local: Option<Local>,
}

pub(super) fn built(
	path: &Path,
	request: Request<'_>,
	mode: &Mode,
) -> miette::Result<Option<Built>> {
	let Request {
		target,
		source,
		sort,
		arg,
		..
	} = request;

	if selection::island_only(source) {
		selection::ensure_local_target(source, sort, target)?;
		let local = mode.open(path)?;
		let fed = vec![island::feed(
			&local,
			arg,
			mode.log(|| Ok(island::log_path(&listen_cache::root()?)))?,
			Arc::new(listen_clock::Wall),
			console::Term::stderr(),
		)?];

		return Ok(Some(Built {
			fed,
			local: Some(local),
		}));
	}

	if selection::forecast_only(source) {
		selection::ensure_local_target(source, sort, target)?;
		let local = mode.open(path)?;

		if arg.backtest {
			forecast::backtest(
				&local,
				&island::log_path(&listen_cache::root()?),
				&listen_cache::root()?,
				&mut listen_terminal::Screen,
			)?;
			return Ok(None);
		}

		let fed = vec![forecast::feed(
			&local,
			arg,
			mode.log(|| Ok(forecast::log_path(&listen_cache::root()?)))?,
			&island::log_path(&listen_cache::root()?),
			&listen_cache::root()?,
			Arc::new(listen_clock::Wall),
		)?];

		return Ok(Some(Built {
			fed,
			local: Some(local),
		}));
	}

	let target = mode.target(target)?;
	selection::ensure(source, sort, &target)?;

	let mut fed = remote(&target, source, sort)?;
	let mut local = None;

	if matches!(target, Target::Username(_))
		&& let Some((opened, local_fed)) = local_feed(path, source, arg, mode)?
	{
		fed.extend(local_fed);
		local = Some(opened);
	}

	Ok(Some(Built { fed, local }))
}

fn local_feed(
	path: &Path,
	source: RecommendSource,
	arg: &IslandArg,
	mode: &Mode,
) -> miette::Result<Option<(Local, Vec<Fed>)>> {
	let island = selection::island(source);
	let forecast = selection::forecast(source);

	if !island && !forecast {
		return Ok(None);
	}

	if !local::ready() {
		island::absent(&mut listen_terminal::Complaint)?;
		return Ok(None);
	}

	let local = mode.open(path)?;
	let mut fed = Vec::new();

	if island {
		fed.push(island::feed(
			&local,
			arg,
			mode.log(|| Ok(island::log_path(&listen_cache::root()?)))?,
			Arc::new(listen_clock::Wall),
			console::Term::stderr(),
		)?);
	}

	if forecast {
		fed.push(forecast::feed(
			&local,
			arg,
			mode.log(|| Ok(forecast::log_path(&listen_cache::root()?)))?,
			&island::log_path(&listen_cache::root()?),
			&listen_cache::root()?,
			Arc::new(listen_clock::Wall),
		)?);
	}

	Ok(Some((local, fed)))
}

fn remote(
	target: &Target,
	source: RecommendSource,
	sort: RecommendSort,
) -> miette::Result<Vec<Fed>> {
	let mut fed = Vec::new();
	let endpoint = Endpoint::real();
	let limiter = limiter();
	let remote = Remote {
		agent: listen_agent::status_kept(),
		clock: &listen_clock::Wall,
		endpoint: &endpoint,
		limiter: &limiter,
	};

	if let Target::Username(username) = target {
		if let Some(weekly) =
			weekly::feed(username, source, &remote, &mut listen_terminal::Complaint)?
		{
			fed.push(weekly);
		}

		if selection::collaborative_filtering(source) {
			fed.push(Fed {
				feed: Box::new(collaborative_filtering::feed(
					username.clone(),
					listen_agent::status_kept().clone(),
					Arc::new(listen_clock::Wall),
					Endpoint::real(),
					limiter.clone(),
				)),
				report: feed::Report::CollaborativeFiltering {
					username: username.clone(),
				},
			});
		}
	}

	if let Target::Artist(mbid) = target {
		fed.push(block_on(listen_count::feed(
			*mbid,
			sort,
			&remote,
			listen_agent::shared(),
		))?);
	}

	Ok(fed)
}
