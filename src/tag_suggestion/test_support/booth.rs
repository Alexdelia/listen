use std::{fs, io::Write};

use console::Term;
use listen_agent::test_support::Answer;
use listen_process::test_support::Script;
use miette::miette;

use crate::{
	endpoint::test_support::Local,
	music_brainz::auth::Client,
	tag_suggestion::upvote::{Ballot, Credential},
};

use super::scratch::Scratch;

const REFRESH_FILE: &str = "musicbrainz-refresh-token.json";
const REFRESH: &str = r#"{"refresh":"old","scope":"rating tag"}"#;

pub(in crate::tag_suggestion) const GRANTED: &[u8] =
	br#"{"access_token":"A","refresh_token":"R","expires_in":3600}"#;

pub(in crate::tag_suggestion) struct Booth {
	pub local: Local,
	pub scratch: Scratch,
	pub script: Script,
}

impl Booth {
	pub(in crate::tag_suggestion) fn ballot<'ballot>(
		&'ballot self,
		credential: Credential,
		out: &'ballot mut dyn Write,
		err: &'ballot mut dyn Write,
		term: &'ballot Term,
	) -> Ballot<'ballot> {
		Ballot {
			cache_root: self.scratch.path(),
			credential,
			err,
			out,
			remote: self.local.remote(),
			run: &self.script,
			term,
		}
	}

	pub(in crate::tag_suggestion) fn logged_in(name: &str, answer_list: Vec<Answer>) -> Self {
		let booth = Self::new(name, answer_list);
		fs::write(booth.scratch.path().join(REFRESH_FILE), REFRESH)
			.expect("the refresh token is planted");

		booth
	}

	pub(in crate::tag_suggestion) fn new(name: &str, answer_list: Vec<Answer>) -> Self {
		Self {
			local: Local::in_turn(answer_list),
			scratch: Scratch::new(name),
			script: Script::new(Vec::new()),
		}
	}
}

pub(in crate::tag_suggestion) fn client() -> Client {
	Client {
		id: String::from("id"),
		secret: String::from("secret"),
	}
}

pub(in crate::tag_suggestion) fn given() -> Credential {
	|_err| Ok(Some(client()))
}

pub(in crate::tag_suggestion) fn absent() -> Credential {
	|_err| Ok(None)
}

pub(in crate::tag_suggestion) fn unreadable() -> Credential {
	|_err| Err(miette!("unreadable credential"))
}
