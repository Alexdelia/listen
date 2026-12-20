use std::path::PathBuf;

use super::log::Log;

pub(in crate::tag_suggestion) enum Program {
	Built(PathBuf),
	Unbuilt(Log),
}
