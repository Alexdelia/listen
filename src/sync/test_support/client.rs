use std::io::Write;

use crate::music_brainz::auth::Client;

pub(in crate::sync) fn client() -> Client {
	Client {
		id: String::from("id"),
		secret: String::from("secret"),
	}
}

pub(in crate::sync) fn given() -> impl Fn(&mut dyn Write) -> miette::Result<Option<Client>> {
	|_err| Ok(Some(client()))
}
