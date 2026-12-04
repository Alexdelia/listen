use std::path::Path;

use serde::Serialize;

use crate::declaration::Source;

use super::super::{recommendation::Recommendation, skip::Skip, stream::Stream};

#[derive(Serialize)]
pub(in crate::recommend) struct Pick {
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub artist: Vec<Source>,
	pub index: usize,
	#[serde(flatten)]
	pub recommendation: Recommendation,
	pub turn: usize,
}

impl Pick {
	pub(in crate::recommend) fn labelled(self, recording: &Path) -> Self {
		Self {
			recommendation: self.recommendation.labelled(recording),
			..self
		}
	}
}

pub(in crate::recommend) fn collect(
	stream: &mut Stream,
	skip: &mut Skip,
	limit: usize,
) -> miette::Result<Vec<Pick>> {
	let mut pick = Vec::new();

	while pick.len() < limit {
		let Some(shown) = stream.next(skip)? else {
			break;
		};

		pick.push(Pick {
			artist: Vec::new(),
			index: shown.index,
			recommendation: shown.recommendation,
			turn: shown.turn,
		});
	}

	Ok(pick)
}
