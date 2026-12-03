use std::thread;

use miette::miette;

pub(super) fn all<A, B, C>(
	first: impl FnOnce() -> miette::Result<A> + Send,
	second: impl FnOnce() -> miette::Result<B> + Send,
	third: impl FnOnce() -> miette::Result<C> + Send,
) -> miette::Result<(A, B, C)>
where
	A: Send,
	B: Send,
	C: Send,
{
	let (done_first, (done_second, done_third)) = both(first, || both(second, third))?;

	Ok((done_first, done_second, done_third))
}

pub(super) fn both<A, B>(
	first: impl FnOnce() -> miette::Result<A> + Send,
	second: impl FnOnce() -> miette::Result<B> + Send,
) -> miette::Result<(A, B)>
where
	A: Send,
	B: Send,
{
	thread::scope(|scope| {
		let aside = scope.spawn(first);
		let here = second()?;

		Ok((joined(aside.join())?, here))
	})
}

pub(super) fn joined<T>(done: thread::Result<miette::Result<T>>) -> miette::Result<T> {
	done.unwrap_or_else(|_| {
		Err(miette!(
			help = "what it had already written is kept, run again to resume from it",
			"a stage died"
		))
	})
}
