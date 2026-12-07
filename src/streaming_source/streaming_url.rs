use musicbrainz_rs::entity::{recording::Recording, relations::RelationContent};

const STREAMING_RELATION: [&str; 2] = ["free streaming", "streaming"];

pub(crate) fn streaming_url(recording: &Recording) -> impl Iterator<Item = String> {
	recording
		.relations
		.iter()
		.flatten()
		.filter(|relation| STREAMING_RELATION.contains(&relation.relation_type.as_str()))
		.filter(|relation| !relation.ended.unwrap_or(false))
		.filter_map(|relation| resource(relation.content.clone()))
}

fn resource(content: RelationContent) -> Option<String> {
	if let RelationContent::Url(url) = content {
		Some(url.resource)
	} else {
		None
	}
}
