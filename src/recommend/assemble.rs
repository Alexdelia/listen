mod artist;
#[cfg(test)]
mod artist_test;
mod built;
#[cfg(test)]
mod built_test;
mod forecast_only;
#[cfg(test)]
mod forecast_only_test;
mod island_only;
#[cfg(test)]
mod island_only_test;
mod local_feed;
mod remote;
#[cfg(test)]
mod remote_test;
mod username;
#[cfg(test)]
mod username_test;

pub(super) use built::{Built, built};
