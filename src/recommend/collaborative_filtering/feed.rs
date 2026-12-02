use super::{super::feed::Feed, cursor::Cursor, fetch, payload};

pub(in crate::recommend) fn feed(username: String) -> impl Feed {
	Cursor::new(move |offset| payload::page(&fetch::recording(&username, offset)?, offset))
}
