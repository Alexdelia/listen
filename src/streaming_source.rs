mod bandcamp;
#[cfg(test)]
mod bandcamp_test;
mod download;
mod recognize;
mod run;
mod soundcloud;
mod source;
mod streaming_url;
mod yt_dlp;

pub(crate) use source::StreamingSource;
pub(crate) use streaming_url::streaming_url;
pub(crate) use yt_dlp::PROGRAM as YT_DLP;
