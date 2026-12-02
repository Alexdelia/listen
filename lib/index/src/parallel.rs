use std::thread;

use miette::miette;

pub(super) fn both<A: Send, B: Send>(
	a: impl FnOnce() -> miette::Result<A> + Send,
	b: impl FnOnce() -> miette::Result<B> + Send,
) -> miette::Result<(A, B)> {
	thread::scope(|scope| {
		let aside = scope.spawn(a);
		let here = b()?;

		Ok((joined(aside.join())?, here))
	})
}

pub(super) fn all<A: Send, B: Send, C: Send>(
	a: impl FnOnce() -> miette::Result<A> + Send,
	b: impl FnOnce() -> miette::Result<B> + Send,
	c: impl FnOnce() -> miette::Result<C> + Send,
) -> miette::Result<(A, B, C)> {
	let (a, (b, c)) = both(a, || both(b, c))?;

	Ok((a, b, c))
}

pub(super) fn joined<T>(done: thread::Result<miette::Result<T>>) -> miette::Result<T> {
	done.unwrap_or_else(|_| {
		Err(miette!(
			help = "what it had already written is kept, run again to resume from it",
			"a stage died"
		))
	})
}
