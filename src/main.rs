mod alias;
#[cfg(test)]
mod alias_test;
mod args;
#[cfg(test)]
mod args_test;
mod ask;
#[cfg(test)]
mod ask_test;
mod bar;
#[cfg(test)]
mod bar_test;
mod cache;
mod completion;
#[cfg(test)]
mod completion_test;
mod declaration;
mod dispatch;
#[cfg(test)]
mod dispatch_test;
mod draw_target;
mod endpoint;
mod env;
mod format;
mod library;
mod listen_brainz;
#[cfg(test)]
mod listen_brainz_test;
mod r#match;
mod meta_brainz;
#[cfg(test)]
mod meta_brainz_test;
mod music_brainz;
mod open;
#[cfg(test)]
mod open_test;
mod outlier;
mod place;
mod prefetch;
mod prompt;
mod recommend;
mod romaji;
mod streaming_source;
mod sync;
mod tag_suggestion;
#[cfg(test)]
mod test_support;
mod utc_stamp;
#[cfg(test)]
mod utc_stamp_test;
mod world;

use dispatch::main;
