use std::collections::HashMap;

use crate::declaration::Q;

#[derive(Default, Debug)]
pub(in crate::sync) struct GroupedEntry<T> {
	pub fs: T,

	pub q: HashMap<Q, T>,

	pub playlist: HashMap<String, T>,
}
