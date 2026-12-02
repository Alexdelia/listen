use crate::args::{IslandArg, RecommendSort, RecommendSource};

#[derive(Clone, Copy)]
pub(crate) struct Request<'a> {
	pub target: Option<&'a str>,
	pub unlistened: bool,
	pub source: RecommendSource,
	pub sort: RecommendSort,
	pub arg: &'a IslandArg,
	pub trace: Option<usize>,
}
