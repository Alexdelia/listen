use crate::recommend::island::cohort::Member;

pub(in crate::recommend::island) fn cohort(size: usize) -> Vec<Member> {
	(0..size)
		.map(|user| Member {
			liked_seed: 1,
			user: i64::try_from(user).unwrap_or_default(),
			weight: 1.0,
		})
		.collect()
}
