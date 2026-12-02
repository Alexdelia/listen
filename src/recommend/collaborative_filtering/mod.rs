mod cursor;
#[cfg(test)]
mod cursor_test;
mod fetch;
mod payload;
#[cfg(test)]
mod payload_test;

use cursor::Cursor;

use super::feed::Feed;

pub(super) fn feed(username: String) -> impl Feed {
	Cursor::new(move |offset| payload::page(&fetch::recording(&username, offset)?, offset))
}
