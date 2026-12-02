use listen_index::Meta;
use serde::Serialize;

use crate::args::{IslandArg, RecommendSort, RecommendSource};

use super::{
	super::{feed, skip::Count, stream::Skipped},
	collect::Pick,
};

#[derive(Serialize)]
pub(in crate::recommend) struct Arg<'a> {
	pub target: Option<&'a str>,
	pub source: RecommendSource,
	pub sort: RecommendSort,
	pub unlistened: bool,
	pub limit: usize,
	#[serde(flatten)]
	pub island: &'a IslandArg,
}

#[derive(Serialize)]
pub(in crate::recommend) struct Document<'a> {
	pub arg: Arg<'a>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub index: Option<&'a Meta>,
	pub skip: Count,
	pub feed: Vec<feed::Report>,
	pub recommendation: Vec<Pick>,
	pub skipped: &'a [Skipped],
}
