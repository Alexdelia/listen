use std::{io::Write, ops::ControlFlow, pin::Pin};

use console::Term;

use crate::recommend::recommendation::Recommendation;

use super::{failure::notice, proceed::proceed, reader::Reader, show::show};

pub(super) struct Step<'step> {
	pub declare: &'step mut (dyn FnMut() -> miette::Result<bool> + Send),
	pub decline: &'step mut (dyn FnMut() -> miette::Result<()> + Send),
	pub run: Pin<Box<dyn Future<Output = miette::Result<bool>> + Send + 'step>>,
}

pub(super) async fn settle(
	out: &mut (dyn Write + Send),
	err: &mut (dyn Write + Send),
	term: &Term,
	index: usize,
	recommendation: Recommendation,
	reader: &Reader<'_>,
	step: Step<'_>,
) -> miette::Result<ControlFlow<()>> {
	show(out, index, recommendation, reader)?;

	let declared = match step.run.await {
		Ok(declared) => declared,
		Err(failure) => {
			notice(err, &failure)?;
			(step.declare)()?
		}
	};

	if !declared {
		(step.decline)()?;
	}

	proceed(out, term)
}
