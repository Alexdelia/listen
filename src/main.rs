mod alias;
#[cfg(test)]
mod alias_test;
mod args;
#[cfg(test)]
mod args_test;
mod ask;
mod bar;
mod cache;
mod completion;
mod declaration;
mod dispatch;
mod env;
mod format;
mod library;
mod listen_brainz;
mod r#match;
mod meta_brainz;
#[cfg(test)]
mod meta_brainz_test;
mod music_brainz;
mod open;
mod outlier;
mod prefetch;
mod prompt;
mod recommend;
mod romaji;
mod streaming_source;
mod sync;
mod tag_suggestion;

use dispatch::main;
