use std::{
	io::Write,
	path::{Path, PathBuf},
};

use crate::literal::literal;

use super::{
	library,
	own::{self, Listener},
	scan::Scan,
	stage::Stage,
};

const POOL: &str = "user.parquet";

const MIN_PLAY_PER_RECORDING: u32 = 3;
const MIN_REPEATED_RECORDING: usize = 20;

#[derive(Debug)]
pub(super) struct Pool {
	pub own: u32,
	pub path: PathBuf,
}

impl Pool {
	pub(super) fn read(&self) -> String {
		format!(
			"read_parquet({path})",
			path = literal(&self.path.to_string_lossy())
		)
	}
}

pub(super) fn of(
	scan: &Scan<'_>,
	library: &Path,
	declared: usize,
	listener: Listener,
	err: &mut dyn Write,
) -> miette::Result<Pool> {
	let own = own::of(scan, library, declared, listener, err)?;
	let path = scan.work().join(POOL);

	scan.step(
		Stage::Pool,
		&path,
		&format!(
			"
select user_id
from {library}
where plays >= {MIN_PLAY_PER_RECORDING} and user_id <> {own}
group by user_id
having count(*) >= {MIN_REPEATED_RECORDING}
",
			library = library::read(library)
		),
	)
	.map(|()| Pool { own, path })
}
