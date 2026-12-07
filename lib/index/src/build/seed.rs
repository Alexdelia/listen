use miette::IntoDiagnostic as _;

use crate::Seed;

use super::scan::Scan;

pub(super) const NAME: &str = "seed";

pub(super) fn declare(scan: &Scan<'_>, declared: &[Seed]) -> miette::Result<()> {
	scan.with(|db| {
		db.execute_batch(&format!(
			"create or replace table {NAME} (mbid uuid, q utinyint);"
		))
		.and_then(|()| db.appender(NAME))
		.map_or_else(Err, |mut appender| {
			declared
				.iter()
				.try_for_each(|entry| {
					appender.append_row(duckdb::params![entry.mbid.to_string(), entry.quality])
				})
				.map_or_else(Err, |()| appender.flush())
		})
	})
	.into_diagnostic()
}
