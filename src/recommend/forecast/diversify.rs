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
	profile::{Near, Profile},
};

pub(super) const DIVERSITY: f32 = 20.0;

pub(in crate::recommend) struct Pick {
	pub mbid: Source,
	pub raw: f32,
	pub expected: f32,
	pub support: u32,
	pub profile: Profile,
	pub near: Vec<Near>,
}

pub(super) struct Stream {
	pick: Vec<Pick>,
	served: Vec<Profile>,
	position: usize,
	allow_known_artist: bool,
	log: Log,
}

pub(super) const fn stream(pick: Vec<Pick>, allow_known_artist: bool, log: Log) -> Stream {
	Stream {
		pick,
		served: Vec::new(),
		position: 0,
		allow_known_artist,
		log,
	}
}

impl feed::Feed for Stream {
	fn next(&mut self, skip: &Skip) -> miette::Result<Option<Recommendation>> {
		self.pick.retain(|pick| !skip.seen(pick.mbid));

		let Some(judged) = self.choose() else {
			return Ok(None);
		};
		let pick = self.pick.swap_remove(judged.index);

		self.log
			.append(&log::Entry::of(&pick, self.allow_known_artist))?;

		let position = self.position;
		self.position += 1;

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
						recording: Labelled(near.mbid),
						q: near.q,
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

struct Judged {
	index: usize,
	worth: f32,
	redundancy: f32,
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
					worth: DIVERSITY.mul_add(-redundancy, pick.expected),
					redundancy,
				}
			})
			.max_by(|a, b| a.worth.total_cmp(&b.worth))
	}

	fn redundancy(&self, pick: &Pick) -> f32 {
		self.served
			.iter()
			.map(|served| pick.profile.cosine(served))
			.fold(0.0, f32::max)
	}
}
