use listen_process::Call;

pub(crate) fn of(call: &Call) -> Vec<String> {
	call.argument_slice()
		.iter()
		.map(|argument| argument.to_string_lossy().into_owned())
		.collect()
}
