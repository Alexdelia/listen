use super::{
	diversify::Pick,
	predict::Scored,
	profile::Profile,
	shape::{self, Shape},
};

pub(super) fn picked(
	db: &duckdb::Connection,
	judged: Vec<(f32, Scored)>,
) -> miette::Result<Vec<Pick>> {
	if judged.is_empty() {
		return Ok(Vec::new());
	}

	let pool: Vec<Scored> = judged.iter().map(|&(_, scored)| scored).collect();

	shape::of(db, &pool).map(|mut shape_table| {
		judged
			.into_iter()
			.map(|(expected, scored)| {
				let shape = shape_table
					.remove(&scored.recording_id)
					.unwrap_or_else(|| Shape {
						near: Vec::new(),
						profile: Profile::default(),
					});

				Pick {
					expected,
					mbid: scored.mbid,
					near: shape.near,
					profile: shape.profile,
					raw: scored.raw,
					support: scored.support,
				}
			})
			.collect()
	})
}
