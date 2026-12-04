use crate::{
	declaration::Source,
	recommend::{
		feed::Feed,
		recommendation::{Origin, Recommendation},
		skip::Skip,
	},
};

struct Failing;

impl Feed for Failing {
	fn next(&mut self, _skip: &Skip) -> miette::Result<Option<Recommendation>> {
		Err(miette::miette!("the feed failed"))
	}
}

pub(in crate::recommend) fn failing() -> Box<dyn Feed> {
	Box::new(Failing)
}

pub(in crate::recommend) fn recommended(nibble: u8) -> Recommendation {
	Recommendation {
		mbid: Source::from_bytes([nibble; 16]),
		origin: Origin::CollaborativeFiltering {
			latest_listened_at: None,
			position: nibble.into(),
			score: 1.0,
		},
	}
}
