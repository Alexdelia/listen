use std::{cmp::Reverse, collections::HashSet};

use crate::declaration::Source;

use super::super::fetch::ListenCount;

pub(in crate::outlier) struct Undeclared {
	pub artist: String,
	pub listen: u32,
	pub mbid: Source,
	pub track: String,
}

pub(super) fn undeclared(listen: &ListenCount, consumed: &HashSet<&Source>) -> Vec<Undeclared> {
	let mut rest = listen
		.iter()
		.filter(|each| !consumed.contains(each.0))
		.map(|(mbid, heard)| Undeclared {
			artist: heard.artist.clone(),
			listen: heard.count,
			mbid: *mbid,
			track: heard.track.clone(),
		})
		.collect::<Vec<_>>();

	rest.sort_by_key(|each| Reverse(each.listen));

	rest
}
