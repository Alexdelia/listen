use listen_agent::test_support::Answer;

pub(in crate::recommend::listen_count) const ARTIST: &str = "beff21d3-88c7-4ee0-8b7a-40b6db22c6d7";

pub(in crate::recommend::listen_count) fn artist(id: &str, name: &str) -> Answer {
	Answer::new(
		200,
		format!(r#"{{"id":"{id}","name":"{name}"}}"#).as_bytes(),
	)
}

pub(in crate::recommend::listen_count) fn browse(
	count: usize,
	entry: &[(&str, Option<&str>)],
) -> Answer {
	let recording = entry
		.iter()
		.map(|each| {
			let (id, released) = *each;

			released.map_or_else(
				|| format!(r#"{{"id":"{id}","title":"a title"}}"#),
				|date| {
					format!(r#"{{"id":"{id}","title":"a title","first-release-date":"{date}"}}"#)
				},
			)
		})
		.collect::<Vec<_>>()
		.join(",");

	Answer::new(
		200,
		format!(r#"{{"recording-count":{count},"recording-offset":0,"recordings":[{recording}]}}"#)
			.as_bytes(),
	)
}
