use const_format::concatcp;

pub(super) const HOST: &str = "bandcamp.com";

const ARTIST_HOST_SUFFIX: &str = concatcp!(".", HOST);
const TRACK_PATH: &str = "track/";

pub(super) fn is_track(url: &str) -> bool {
	let Some(rest) = url.strip_prefix("https://") else {
		return false;
	};
	let Some((host, path)) = rest.split_once('/') else {
		return false;
	};

	host.ends_with(ARTIST_HOST_SUFFIX) && path.starts_with(TRACK_PATH)
}
