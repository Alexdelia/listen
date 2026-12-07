use crate::test_support::listener_dump::{archive_of, lines};

pub(super) use crate::test_support::listener_dump::{REACH, listed};

pub(super) const ID: u32 = 35598;
pub(super) const NAME: &str = "Alexdelia";
const OPEN: &str = "dump/2026/08/23.listens";

pub(super) fn line(id: u32, name: &str) -> String {
	lines(&[&format!("{{\"user_id\":{id},\"user_name\":\"{name}\"}}")])
}

pub(super) fn archived(listing: &str) -> Vec<u8> {
	archive_of(&[(OPEN, listing)])
}
