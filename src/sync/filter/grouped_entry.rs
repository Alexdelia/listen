use std::collections::HashMap;

use crate::declaration::Q;

#[derive(Default, Debug)]
pub(in crate::sync) struct GroupedEntry<T> {
	pub fs: T,

	pub playlist: HashMap<String, T>,

	pub quality: HashMap<Q, T>,
}
