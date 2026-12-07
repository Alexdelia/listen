use musicbrainz_rs::entity::alias::Alias;

pub(crate) fn other_name<'alias>(
	alias: Option<&'alias [Alias]>,
	title: &str,
) -> Option<&'alias str> {
	alias
		.into_iter()
		.flatten()
		.filter(|candidate| candidate.primary == Some(true))
		.map(|candidate| candidate.name.trim())
		.find(|name| *name != title.trim())
}
