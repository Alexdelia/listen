use std::sync::Arc;

use listen_clock::Clock;

use crate::declaration::Source;

use super::{
	super::{
		feed,
		labelled::Labelled,
		log::Log,
		recommendation::{self, Origin, Recommendation},
		skip::Skip,
	},
	log,
	profile::Profile,
	shape::Near,
};

pub(super) const DIVERSITY: f32 = 20.0;

pub(super) struct Pick {
	pub expected: f32,
	pub mbid: Source,
	pub near: Vec<Near>,
	pub profile: Profile,
	pub raw: f32,
	pub support: u32,
}

pub(super) struct Stream {
	allow_known_artist: bool,
	clock: Arc<dyn Clock>,
	log: Log,
	pick: Vec<Pick>,
	position: usize,
	served: Vec<Profile>,
}

struct Judged {
	index: usize,
	redundancy: f32,
	worth: f32,
}

impl feed::Feed for Stream {
	fn next(&mut self, skip: &Skip) -> miette::Result<Option<Recommendation>> {
		self.pick.retain(|pick| !skip.seen(pick.mbid));

		let Some(judged) = self.choose() else {
			return Ok(None);
		};
		let pick = self.pick.swap_remove(judged.index);

		self.log.append(&log::Entry::of(
			&pick,
			self.allow_known_artist,
			self.clock.as_ref(),
		))?;

		let position = self.position;
		self.position = position.saturating_add(1);

		let recommendation = Recommendation {
			mbid: pick.mbid,
			origin: Origin::Forecast {
				expected: pick.expected,
				raw: pick.raw,
				support: pick.support,
				near: pick
					.near
					.iter()
					.map(|near| recommendation::Near {
						recording: Labelled::new(near.mbid, None),
						quality: near.quality,
					})
					.collect(),
				position,
				worth: judged.worth,
				redundancy: judged.redundancy,
			},
		};
		self.served.push(pick.profile);

		Ok(Some(recommendation))
	}
}

impl Stream {
	fn choose(&self) -> Option<Judged> {
		self.pick
			.iter()
			.enumerate()
			.map(|(index, pick)| {
				let redundancy = self.redundancy(pick);

				Judged {
					index,
					redundancy,
					worth: DIVERSITY.mul_add(-redundancy, pick.expected),
				}
			})
			.max_by(|left, right| left.worth.total_cmp(&right.worth))
	}

	fn redundancy(&self, pick: &Pick) -> f32 {
		self.served
			.iter()
			.map(|served| pick.profile.cosine(served))
			.fold(0.0, f32::max)
	}
}

pub(super) const fn stream(
	pick: Vec<Pick>,
	allow_known_artist: bool,
	log: Log,
	clock: Arc<dyn Clock>,
) -> Stream {
	Stream {
		allow_known_artist,
		clock,
		log,
		pick,
		position: 0,
		served: Vec::new(),
	}
}
