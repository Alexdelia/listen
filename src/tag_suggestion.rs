mod mapping;
#[cfg(test)]
mod mapping_test;
mod model;
mod output;
#[cfg(test)]
mod output_test;
mod select;
#[cfg(test)]
mod select_test;
mod suggest;
mod upvote;
mod vocabulary;
#[cfg(test)]
mod vocabulary_test;

pub(crate) use suggest::suggest;
