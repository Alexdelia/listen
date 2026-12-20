use std::io::Write;

pub(crate) trait Pending: Send {
	fn attach(self: Box<Self>, out: &mut dyn Write, err: &mut dyn Write) -> miette::Result<()>;
}
