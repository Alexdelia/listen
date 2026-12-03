#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stream {
	Inherit,
	Null,
	Piped,
}
