use std::{io::Write, path::PathBuf};

use console::Term;
use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use crate::place::Place;

use super::{
	local::{self, Local},
	log::Log,
	target::{self, Target},
};

#[derive(Clone, Copy)]
pub(super) enum Mode {
	Interactive,
	Trace { limit: usize },
}

impl Mode {
	pub(super) fn log(self, path: PathBuf) -> Log {
		match self {
			Self::Interactive => Log::file(path),
			Self::Trace { limit: _limit } => Log::off(),
		}
	}

	pub(super) const fn of(trace: Option<usize>) -> Self {
		match trace {
			Some(limit) => Self::Trace { limit },
			None => Self::Interactive,
		}
	}

	pub(super) fn open(
		self,
		place: &Place<'_>,
		agent: &Agent,
		clock: &dyn Clock,
		run: &dyn Run,
		err: &mut (dyn Write + Send),
		term: &Term,
	) -> miette::Result<Local> {
		match self {
			Self::Interactive => local::open(place, agent, clock, run, err, term),
			Self::Trace { limit: _limit } => local::standing(place),
		}
	}

	pub(super) fn target(
		self,
		place: &Place<'_>,
		term: &Term,
		out: &mut dyn Write,
		asked: Option<&str>,
	) -> miette::Result<Target> {
		match self {
			Self::Interactive => target::resolve(place.cache, term, out, asked),
			Self::Trace { limit: _limit } => target::known(place.cache, asked),
		}
	}
}
