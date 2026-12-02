use console::style;

use crate::open;

use super::clipboard;

pub(in crate::r#match) fn musicbrainz(mbid: &str, url: &str) -> miette::Result<()> {
	clipboard::copy(url)?;
	open::open(&format!("https://musicbrainz.org/recording/{mbid}/edit"))?;
	println!(
		"{} add free streaming relationship (copied)",
		style("musicbrainz").bold()
	);

	Ok(())
}
