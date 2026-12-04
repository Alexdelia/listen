pub(super) fn pair<First, Second, Error>(
	first: Result<First, Error>,
	second: Result<Second, Error>,
) -> Result<(First, Second), Error> {
	first.map_or_else(Err, |one| second.map(|two| (one, two)))
}
