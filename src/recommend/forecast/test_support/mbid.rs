use crate::declaration::Source;

const ARTIST_BASE: u128 = 1 << 64;

pub(super) fn artist(recording: u32, shared: &[(u32, u32)]) -> Source {
	let artist = shared
		.iter()
		.find(|&&(of, _)| of == recording)
		.map_or(recording, |&(_, artist)| artist);

	Source::from_u128(ARTIST_BASE + u128::from(artist))
}

pub(in crate::recommend::forecast) fn mbid(recording: u32) -> Source {
	Source::from_u128(u128::from(recording) + 1)
}
