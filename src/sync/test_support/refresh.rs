use std::{fs, path::Path};

const REFRESH_FILE: &str = "musicbrainz-refresh-token.json";

const REFRESH: &str = r#"{"refresh":"old","scope":"rating tag"}"#;

pub(in crate::sync) fn plant_refresh(cache_root: &Path) {
	fs::write(cache_root.join(REFRESH_FILE), REFRESH).expect("the refresh token is planted");
}
