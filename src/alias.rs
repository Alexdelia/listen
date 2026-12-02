use musicbrainz_rs::entity::alias::Alias;

pub(crate) fn other_name<'a>(alias: Option<&'a [Alias]>, title: &str) -> Option<&'a str> {
	alias
		.into_iter()
		.flatten()
		.filter(|a| a.primary == Some(true))
		.map(|a| a.name.trim())
		.find(|name| *name != title.trim())
}
