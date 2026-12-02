use super::{diversify::Pick, predict::Scored, profile};

pub(super) fn picked(
	db: &duckdb::Connection,
	judged: Vec<(f32, Scored)>,
) -> miette::Result<Vec<Pick>> {
	if judged.is_empty() {
		return Ok(Vec::new());
	}

	let pool: Vec<Scored> = judged.iter().map(|(_, scored)| *scored).collect();
	let mut shape = profile::of(db, &pool)?;

	Ok(judged
		.into_iter()
		.map(|(expected, scored)| {
			let shape = shape
				.remove(&scored.recording_id)
				.unwrap_or_else(|| profile::Shape {
					profile: profile::Profile::default(),
					near: Vec::new(),
				});

			Pick {
				mbid: scored.mbid,
				raw: scored.raw,
				expected,
				support: scored.support,
				profile: shape.profile,
				near: shape.near,
			}
		})
		.collect())
}
