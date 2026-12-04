use listen_index::Meta;
use serde::Serialize;

use crate::args::{IslandArg, RecommendSort, RecommendSource};

use super::{
	super::{feed, skip::Count, stream::Skipped},
	collect::Pick,
};

#[derive(Serialize)]
pub(in crate::recommend) struct Arg<'arg> {
	#[serde(flatten)]
	pub island: &'arg IslandArg,
	pub limit: usize,
	pub sort: RecommendSort,
	pub source: RecommendSource,
	pub target: Option<&'arg str>,
	pub unlistened: bool,
}

#[derive(Serialize)]
pub(in crate::recommend) struct Document<'document> {
	pub arg: Arg<'document>,
	pub feed: Vec<feed::Report>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub index: Option<&'document Meta>,
	pub recommendation: Vec<Pick>,
	pub skip: Count,
	pub skipped: &'document [Skipped],
}
