use std::path::Path;

use listen_process::Call;

use crate::{
	library,
	streaming_source::yt_dlp::{PROGRAM, command},
};

#[test]
fn the_call_extracts_the_audio_of_the_url_to_the_path() {
	let call = command(
		"https://www.youtube.com/watch?v=abc",
		Path::new("/music/song.mp3"),
	);

	assert_eq!(
		call,
		Call::new("yt-dlp").argument_list([
			"--quiet",
			"--extractor-args",
			"youtube:player_client=web_embedded,default",
			"--extract-audio",
			"--audio-format",
			library::recording::EXT,
			"--add-metadata",
			"--embed-thumbnail",
			"--ppa",
			"EmbedThumbnail+ffmpeg_o:-c:v png -vf crop=\"'if(gt(ih,iw),iw,ih)':'if(gt(iw,ih),ih,iw)'\"",
			"--output",
			"/music/song.mp3",
			"https://www.youtube.com/watch?v=abc",
		])
	);
}

#[test]
fn the_program_is_yt_dlp() {
	assert_eq!(PROGRAM, "yt-dlp");
}
