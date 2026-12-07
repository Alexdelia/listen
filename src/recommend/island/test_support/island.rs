use crate::recommend::island::partition::Island;

pub(in crate::recommend::island) fn island(name: &str, member: &[usize]) -> Island {
	Island {
		member: member.to_vec(),
		name: name.to_owned(),
	}
}
