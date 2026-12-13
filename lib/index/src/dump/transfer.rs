mod assemble;
#[cfg(test)]
mod assemble_test;
mod fetch;
#[cfg(test)]
mod fetch_test;
mod limit;
#[cfg(test)]
mod limit_test;
mod part;
#[cfg(test)]
mod part_test;
mod plan;
#[cfg(test)]
mod plan_test;
mod state;
#[cfg(test)]
mod state_test;
#[cfg(test)]
mod test_support;
mod wire;
#[cfg(test)]
mod wire_test;

pub(in crate::dump) use fetch::pulled;

#[derive(Clone, Copy)]
pub(in crate::dump) enum Adopt {
	Allowed,
	Refused,
}
