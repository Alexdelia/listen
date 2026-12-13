use super::super::rsync;

const MODULE: &str = "listenbrainz/incremental";
pub(super) const SUFFIX: &str = "-incremental";
pub(super) const ARCHIVE: &str = "listenbrainz-spark-dump-";
pub(super) const EXT: &str = ".tar";

pub(super) fn module_url() -> String {
	format!("{host}/{MODULE}/", host = rsync::HOST)
}

pub(super) fn dump_url(name: &str) -> String {
	format!("{host}/{MODULE}/{name}/", host = rsync::HOST)
}

pub(super) fn http_dump_url(base: &str, name: &str) -> String {
	format!("{base}/{MODULE}/{name}/")
}

pub(super) fn pattern() -> String {
	format!("{ARCHIVE}*{SUFFIX}{EXT}")
}
