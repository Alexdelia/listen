mod artist;
#[cfg(test)]
mod artist_test;
mod collect;
#[cfg(test)]
mod collect_test;
mod document;
#[cfg(test)]
mod document_test;
mod write;
#[cfg(test)]
mod write_test;

pub(super) use artist::attach as attach_artist;
pub(super) use collect::collect;
pub(super) use document::{Arg, Document};
pub(super) use write::write;
