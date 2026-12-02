use console::style;
use musicbrainz_rs::entity::recording::Recording;

use crate::{alias, r#match::duration};

use super::{aside::aside, credit::credit_line};

pub(in crate::r#match) fn recording(recording: &Recording, title: &str, length: i64) {
	println!(
		"{}{aka}{comment} {} {} {}",
		style(&title).bold(),
		style("-").dim(),
		style(&credit_line(recording.artist_credit.as_deref())).bold(),
		style(&duration::fmt(Some(length))).cyan(),
		aka = aside(alias::other_name(recording.aliases.as_deref(), title)),
		comment = aside(recording.disambiguation.as_deref())
	);
}
