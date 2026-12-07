use listen_agent::test_support::Answer;
use serde_json::{Value, json};

pub(in crate::outlier) fn recording(
	mbid: Option<&str>,
	count: u32,
	track: &str,
	artist: &str,
) -> Value {
	json!({
		"recording_mbid": mbid,
		"listen_count": count,
		"track_name": track,
		"artist_name": artist,
	})
}

pub(in crate::outlier) fn listen_stat(total: usize, recording_list: &[Value]) -> Answer {
	Answer::new(
		200,
		json!({
			"payload": {
				"count": recording_list.len(),
				"total_recording_count": total,
				"recordings": recording_list,
			}
		})
		.to_string()
		.as_bytes(),
	)
}
