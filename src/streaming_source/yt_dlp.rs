use std::path::Path;

use listen_process::Call;

use crate::library;

pub(crate) const PROGRAM: &str = "yt-dlp";

const PLAYER_CLIENT_SERVING_NON_403_URL: &str = "youtube:player_client=web_embedded,default";

pub(super) fn command(url: &str, path: &Path) -> Call {
	Call::new(PROGRAM).argument_list([
		"--quiet",
		"--extractor-args",
		PLAYER_CLIENT_SERVING_NON_403_URL,
		"--extract-audio",
		"--audio-format",
		library::recording::EXT,
		"--add-metadata",
		"--embed-thumbnail",
		"--ppa",
		"EmbedThumbnail+ffmpeg_o:-c:v png -vf crop=\"'if(gt(ih,iw),iw,ih)':'if(gt(iw,ih),ih,iw)'\"",
		"--output",
		path.to_string_lossy().as_ref(),
		url,
	])
}
