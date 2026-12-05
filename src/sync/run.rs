use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use async_std::{channel::Sender, task::block_on};
use console::Term;
use indicatif::ProgressBar;

use crate::{
	bar,
	declaration::{Entry, Source, parse},
	endpoint::Endpoint,
	env::{self, Var},
	library,
	meta_brainz::limiter,
	music_brainz::{self, auth},
	prefetch::Prefetch,
	prompt,
};

use super::{
	channel::Status,
	filter, gain,
	process::process,
	progress::{self, Count},
	rate,
	rating::{Rating, acquire_rating},
	refresh, report,
};

pub(crate) fn run(path: &Path, refresh_metadata: bool) -> miette::Result<()> {
	if refresh_metadata {
		return refreshed(path);
	}

	env::load()?;

	let list = parse::parse(path)?;

	if let Err(e) = Prefetch::cached().and_then(|prefetch| prefetch.prune()) {
		eprintln!("{e:?}");
	}

	let pending = rating_pending(&list)?;

	let filter::Filtered { entry: sync, kept } = filter::sync(&library_dir(), list)?;

	let remove = report::report(&mut listen_terminal::Screen, &sync)?;

	if remove {
		let yes = prompt::confirm(&Term::stderr(), "proceed with update", true)?;

		if !yes {
			return Ok(());
		}
	}

	let ungained = match gain::ready(&listen_process::System) {
		Ok(()) => Some(ungained(kept)),
		Err(e) => {
			eprintln!("{:?}", e.wrap_err("no replaygain is written this run"));
			None
		}
	};

	let (tx, rx) = async_std::channel::unbounded::<Status>();

	let rating = rating(pending, &tx);

	let total = Count {
		fetch: sync.fs.add.len(),
		gain: ungained
			.as_ref()
			.map_or(0, |ungained| sync.fs.add.len() + ungained.len()),
		remove: sync.fs.remove.len(),
		playlist: sync.quality.len() + sync.playlist.len(),
		rating: rating.count,
	};

	process(sync, ungained, rating.submission, tx);
	println!();
	progress::render(total, &rx)
}

fn refreshed(path: &Path) -> miette::Result<()> {
	gain::ready(&listen_process::System)?;
	let list = parse::parse(path)?;
	let recording_dir = Path::new(library::recording::DIR);
	block_on(refresh::metadata::run(
		&list,
		&music_brainz::client(&Endpoint::real(), listen_agent::shared(), &limiter()),
		&mut refresh::Walk {
			bar: &ProgressBar::new(0).with_style(bar::template("metadata", "green")?),
			err: &mut listen_terminal::Complaint,
			recording_dir,
		},
	))?;
	refresh::gain::run(
		&list,
		&listen_process::System,
		&mut refresh::Walk {
			bar: &ProgressBar::new(0).with_style(bar::template("gain", "white")?),
			err: &mut listen_terminal::Complaint,
			recording_dir,
		},
	)
}

fn ungained(kept: Vec<Source>) -> Vec<PathBuf> {
	kept.into_iter()
		.map(library::recording::path)
		.filter(|path| !library::gain::carried(path))
		.collect()
}

fn library_dir() -> filter::LibraryDir<'static> {
	filter::LibraryDir {
		playlist: Path::new(library::playlist::DIR),
		recording: Path::new(library::recording::DIR),
	}
}

fn rating(pending: Option<rate::Pending>, tx: &Sender<Status>) -> Rating {
	acquire_rating(
		pending,
		&mut rate::Login {
			err: &mut listen_terminal::Complaint,
			out: &mut listen_terminal::Screen,
			run: &listen_process::System,
			term: &Term::stderr(),
		},
		tx,
	)
}

fn rating_pending(list: &[Entry]) -> miette::Result<Option<rate::Pending>> {
	rate::pending(
		list,
		rate::client(
			env::enabled_unless_off(Var::MusicBrainzRating),
			&auth::client,
			&mut listen_terminal::Complaint,
		)?,
		listen_cache::root(),
		rating_wire(),
		&mut listen_terminal::Complaint,
	)
}

fn rating_wire() -> rate::Wire {
	rate::Wire {
		agent: listen_agent::status_kept().clone(),
		clock: Arc::new(listen_clock::Wall),
		endpoint: Endpoint::real(),
		limiter: limiter(),
	}
}
