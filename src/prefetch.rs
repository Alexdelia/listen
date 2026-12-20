mod adopt;
#[cfg(test)]
mod adopt_test;
mod discard;
#[cfg(test)]
mod discard_test;
mod fetch;
#[cfg(test)]
mod fetch_test;
mod prune;
#[cfg(test)]
mod prune_test;
mod removal;
#[cfg(test)]
mod removal_test;
mod store;
#[cfg(test)]
mod store_test;
#[cfg(test)]
mod test_support;

pub(crate) use store::Prefetch;
