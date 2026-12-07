use std::{fs, path::Path};

use id3::{Tag, TagLike as _, Version};

use crate::{declaration::Source, library::recording::path_in};

pub(in crate::sync) fn tagged(dir: &Path, source: Source, title: &str, artist: &str) {
	let mut tag = Tag::new();
	tag.set_title(title);
	tag.set_artist(artist);
	let path = path_in(dir, source);
	fs::write(&path, []).expect("the recording is created");
	tag.write_to_path(&path, Version::Id3v24)
		.expect("the tag is written");
}
