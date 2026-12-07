use crate::args::{IslandArg, RecommendSort, RecommendSource};

#[derive(Clone, Copy)]
pub(crate) struct Request<'request> {
	pub arg: &'request IslandArg,
	pub sort: RecommendSort,
	pub source: RecommendSource,
	pub target: Option<&'request str>,
	pub trace: Option<usize>,
	pub unlistened: bool,
}
