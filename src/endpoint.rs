mod real;
#[cfg(test)]
mod real_test;
mod remote;
#[cfg(test)]
pub(crate) mod test_support;

pub(crate) use remote::Remote;

pub(crate) struct Endpoint {
	pub listenbrainz_api: String,
	pub musicbrainz_authority: String,
	pub musicbrainz_https: bool,
	pub musicbrainz_web: String,
}
