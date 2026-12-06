mod real;
#[cfg(test)]
mod real_test;
mod remote;
#[cfg(test)]
pub(crate) mod test_support;

pub(crate) use remote::Remote;

#[derive(Clone)]
pub(crate) struct Endpoint {
	pub hugging_face: String,
	pub listenbrainz_api: String,
	pub musicbrainz_authority: String,
	pub musicbrainz_https: bool,
	pub musicbrainz_web: String,
	pub youtube_music: String,
}
