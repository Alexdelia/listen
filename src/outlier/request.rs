#[derive(Clone, Copy)]
pub(super) struct Request<'request> {
	pub api: bool,
	pub interactive: bool,
	pub refresh: bool,
	pub username: Option<&'request str>,
}
