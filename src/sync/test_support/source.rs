use crate::declaration::Source;

pub(in crate::sync) const fn source(number: u128) -> Source {
	Source::from_u128(number)
}
