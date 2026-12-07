use std::{collections::HashSet, path::Path};

use serde::Serialize;

use crate::declaration::Source;

use super::{declared, declined};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Reason {
	Declared,
	Declined,
	Duplicate,
	Listened,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Count {
	pub declared: usize,
	pub declined: usize,
}

#[derive(Default)]
pub(super) struct Skip {
	declared: HashSet<Source>,
	declined: HashSet<Source>,
	shown: HashSet<Source>,
}

impl Skip {
	pub(super) fn admit(&mut self, mbid: Source) -> Option<Reason> {
		if self.fresh(mbid) {
			None
		} else {
			self.stale(mbid)
		}
	}

	pub(super) fn count(&self) -> Count {
		Count {
			declared: self.declared.len(),
			declined: self.declined.len(),
		}
	}

	pub(super) fn fresh(&mut self, mbid: Source) -> bool {
		self.stale(mbid).is_none() && self.shown.insert(mbid)
	}

	pub(super) fn load(declaration: &Path, cache: &Path) -> miette::Result<Self> {
		Ok(Self::new(
			declared::sources(declaration)?,
			declined::load(cache)?,
		))
	}

	pub(super) fn new(declared: HashSet<Source>, declined: HashSet<Source>) -> Self {
		Self {
			declared,
			declined,
			shown: HashSet::new(),
		}
	}

	pub(super) fn seen(&self, mbid: Source) -> bool {
		self.stale(mbid).is_some()
	}

	pub(super) fn stale(&self, mbid: Source) -> Option<Reason> {
		if self.declared.contains(&mbid) {
			return Some(Reason::Declared);
		}

		if self.declined.contains(&mbid) {
			return Some(Reason::Declined);
		}

		self.shown.contains(&mbid).then_some(Reason::Duplicate)
	}
}
