use std::{collections::HashMap, path::Path};

use crate::{
	declaration::{Entry, Source},
	library,
};

pub(super) type Meta = HashMap<Source, (String, String)>;

pub(super) fn declared(recording: &Path, list: &[Entry]) -> Meta {
	list.iter()
		.filter_map(|entry| {
			library::tag::title_artist_in(recording, entry.s)
				.map(|title_artist| (entry.s, title_artist))
		})
		.collect()
}
