use std::mem;

use musicbrainz_rs::entity::recording::Recording;

use crate::streaming_source::{self, StreamingSource};

pub(super) enum Streaming {
	SoundCloud,
	Bandcamp,
	YouTubeMusic(Vec<String>),
}

impl Streaming {
	const fn priority(&self) -> u8 {
		match self {
			Self::SoundCloud => StreamingSource::SoundCloud.priority(),
			Self::Bandcamp => StreamingSource::Bandcamp.priority(),
			Self::YouTubeMusic(_) => StreamingSource::YouTubeMusic.priority(),
		}
	}

	pub(super) const fn name(&self) -> &'static str {
		match self {
			Self::SoundCloud => "soundcloud",
			Self::Bandcamp => "bandcamp",
			Self::YouTubeMusic(_) => "youtube music",
		}
	}
}

pub(super) fn streaming(recording: &Recording) -> Option<Streaming> {
	streaming_source::streaming_url(recording)
		.filter_map(|url| classify(&url))
		.reduce(prefer)
}

pub(super) fn url(recording: &Recording, streaming: &Streaming) -> Option<String> {
	streaming_source::streaming_url(recording).find(|url| {
		classify(url)
			.is_some_and(|linked| mem::discriminant(&linked) == mem::discriminant(streaming))
	})
}

fn prefer(kept: Streaming, next: Streaming) -> Streaming {
	match (kept, next) {
		(Streaming::YouTubeMusic(mut ids), Streaming::YouTubeMusic(more)) => {
			for id in more {
				if !ids.contains(&id) {
					ids.push(id);
				}
			}
			Streaming::YouTubeMusic(ids)
		}
		(kept, next) if next.priority() < kept.priority() => next,
		(kept, _) => kept,
	}
}

fn classify(url: &str) -> Option<Streaming> {
	match StreamingSource::try_from(url).ok()? {
		StreamingSource::SoundCloud => Some(Streaming::SoundCloud),
		StreamingSource::Bandcamp => Some(Streaming::Bandcamp),
		StreamingSource::YouTubeMusic => video_id(url).map(|id| Streaming::YouTubeMusic(vec![id])),
		StreamingSource::YouTube => None,
	}
}

pub(super) fn video_id(url: &str) -> Option<String> {
	let query = url
		.strip_prefix(StreamingSource::YouTubeMusic.base_url().as_str())?
		.strip_prefix("/watch?")?;

	query
		.split('&')
		.find_map(|param| param.strip_prefix("v="))
		.map(str::to_string)
}
