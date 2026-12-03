use miette::miette;

use crate::dump::{Pending, listed};

const KEEPING: &str = "what stands as it stands";

fn read(pending: miette::Result<Vec<Pending>>) -> Option<Vec<Pending>> {
	listed(pending, KEEPING).unwrap()
}

#[test]
fn nothing_published_can_be_read_leaves_what_stands_where_it_is() {
	assert!(read(Err(miette!("rsync is not here"))).is_none());
}

#[test]
fn what_is_published_is_read_as_it_comes() {
	assert!(read(Ok(Vec::new())).is_some_and(|pending| pending.is_empty()));
}
