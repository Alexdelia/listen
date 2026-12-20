use musicbrainz_rs::entity::recording::Recording;

use super::pending::Pending;

pub(crate) trait Suggest: Sync {
	fn start(&self, recording: &Recording, url: Option<&str>) -> Box<dyn Pending + '_>;
}
