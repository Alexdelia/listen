mod mapping;
#[cfg(test)]
mod mapping_test;
mod model;
mod output;
#[cfg(test)]
mod output_test;
mod run;
#[cfg(test)]
mod run_test;
mod screen;
#[cfg(test)]
mod screen_test;
mod select;
#[cfg(test)]
mod select_test;
mod suggest;
#[cfg(test)]
mod suggest_test;
mod suggester;
#[cfg(test)]
mod suggester_test;
#[cfg(test)]
mod test_support;
mod upvote;
mod vocabulary;
#[cfg(test)]
mod vocabulary_test;

pub(crate) use suggester::Suggester;
