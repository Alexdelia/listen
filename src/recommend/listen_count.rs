mod artist;
#[cfg(test)]
mod artist_test;
mod browse;
#[cfg(test)]
mod browse_test;
mod catalogue;
#[cfg(test)]
mod catalogue_test;
mod feed;
#[cfg(test)]
mod feed_test;
mod fetch;
#[cfg(test)]
mod fetch_test;
mod payload;
#[cfg(test)]
mod payload_test;
mod rank;
#[cfg(test)]
mod rank_test;
mod release_date;
#[cfg(test)]
mod release_date_test;
mod render;
#[cfg(test)]
mod render_test;
mod report;
#[cfg(test)]
mod report_test;
#[cfg(test)]
mod test_support;

pub(super) use feed::feed;
pub(super) use report::Report;
