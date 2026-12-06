mod bandcamp;
#[cfg(test)]
mod bandcamp_test;
mod download;
#[cfg(test)]
mod download_test;
mod recognize;
#[cfg(test)]
mod recognize_test;
mod run;
#[cfg(test)]
mod run_test;
mod soundcloud;
#[cfg(test)]
mod soundcloud_test;
mod source;
#[cfg(test)]
mod source_test;
mod streaming_url;
#[cfg(test)]
mod streaming_url_test;
#[cfg(test)]
pub(crate) mod test_support;
mod yt_dlp;
#[cfg(test)]
mod yt_dlp_test;

pub(crate) use source::StreamingSource;
pub(crate) use streaming_url::streaming_url;
pub(crate) use yt_dlp::PROGRAM as YT_DLP;
