use serde::Serialize;

use crate::declaration::Source;

use super::super::{recommendation::Recommendation, skip::Skip, stream::Stream};

#[derive(Serialize)]
pub(in crate::recommend) struct Pick {
	pub index: usize,
	pub turn: usize,
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub artist: Vec<Source>,
	#[serde(flatten)]
	pub recommendation: Recommendation,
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
			index: shown.index,
			turn: shown.turn,
			artist: Vec::new(),
			recommendation: shown.recommendation,
		});
	}

	Ok(pick)
}
