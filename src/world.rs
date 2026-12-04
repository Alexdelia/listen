mod real;
#[cfg(test)]
mod real_test;
#[cfg(test)]
pub(crate) mod test_support;

use std::io::Write;

pub(crate) use real::real;

pub(crate) struct World {
	pub out: Box<dyn Write>,
}
