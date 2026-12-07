use crate::streaming_source::StreamingSource;

pub(super) fn sort<F>(urls: &mut [(StreamingSource, String)], is_song: F)
where
	F: Fn(&str) -> bool,
{
	let youtube_music_to_choose_from =
		urls.iter().filter(|pair| is_youtube_music(&pair.0)).count() > 1;

	urls.sort_by_cached_key(|pair| {
		let video = youtube_music_to_choose_from && is_youtube_music(&pair.0) && !is_song(&pair.1);

		(pair.0.priority(), video)
	});
}

const fn is_youtube_music(source: &StreamingSource) -> bool {
	matches!(source, StreamingSource::YouTubeMusic)
}
