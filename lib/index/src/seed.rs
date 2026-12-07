use uuid::Uuid;

#[derive(Clone, Copy, Debug)]
pub struct Seed {
	pub mbid: Uuid,
	pub quality: u8,
}
