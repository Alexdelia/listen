use crate::{
	declaration::Source,
	recommend::island::seed::{Library, Listener, Seed},
};

pub(in crate::recommend::island) fn library(listener: &[&[u32]], user: usize) -> Library {
	let seed: Vec<Seed> = listener
		.iter()
		.enumerate()
		.map(|(step, audience)| Seed {
			listener: audience
				.iter()
				.map(|one| Listener {
					user: *one,
					weight: 1.0,
				})
				.collect(),
			mbid: Source::from_bytes([u8::try_from(step).unwrap_or_default(); 16]),
			quality: 3,
		})
		.collect();

	Library {
		declared: seed.iter().map(|one| one.mbid).collect(),
		seed,
		user: (0..i64::try_from(user).unwrap_or_default()).collect(),
	}
}
