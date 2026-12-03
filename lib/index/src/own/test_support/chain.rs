use std::path::Path;

use crate::{dump::Pending, test_support::chain::staged};

use super::{listen::Listen, shard::plant};

pub(in crate::own) fn planted(
	root: &Path,
	pending: &Pending,
	window: [&str; 2],
	listen_list: &[Listen],
) {
	staged(root, pending, window, &|stage| {
		if !listen_list.is_empty() {
			plant(stage, listen_list);
		}
	});
}
