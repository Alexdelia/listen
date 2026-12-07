pub(in crate::own) const OWN: u32 = 7;
pub(in crate::own) const OTHER: u32 = 8;

pub(in crate::own) const AAAA: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
pub(in crate::own) const BBBB: &str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

pub(in crate::own) struct Listen {
	pub artist: &'static str,
	pub at: &'static str,
	pub mbid: &'static str,
	pub track: &'static str,
	pub user: u32,
}

pub(in crate::own) fn listen(user: u32, mbid: &'static str, at: &'static str) -> Listen {
	Listen {
		artist: "UNDEAD CORPORATION",
		at,
		mbid,
		track: "Fairy Dance",
		user,
	}
}
