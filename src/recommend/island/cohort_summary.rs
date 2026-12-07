use std::cmp::Ordering;

use serde::Serialize;

use super::cohort;

pub(super) const TOP: usize = 20;

#[derive(Serialize)]
pub(super) struct Cohort {
	pub liked_seed: Option<Spread<u32>>,
	pub size: usize,
	pub top: Vec<Member>,
	pub weight: Option<Spread<f32>>,
}

#[derive(Serialize)]
pub(super) struct Member {
	pub liked_seed: u32,
	pub user: i64,
	pub weight: f32,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Spread<T> {
	pub max: T,
	pub median: T,
	pub min: T,
}

impl Cohort {
	pub(super) fn of(member: &[cohort::Member]) -> Self {
		Self {
			liked_seed: spread(member.iter().map(|one| one.liked_seed).collect(), Ord::cmp),
			size: member.len(),
			top: member
				.iter()
				.take(TOP)
				.map(|one| Member {
					liked_seed: one.liked_seed,
					user: one.user,
					weight: one.weight,
				})
				.collect(),
			weight: spread(
				member.iter().map(|one| one.weight).collect(),
				f32::total_cmp,
			),
		}
	}
}

pub(super) fn spread<Value>(
	mut value: Vec<Value>,
	order: impl Fn(&Value, &Value) -> Ordering,
) -> Option<Spread<Value>>
where
	Value: Copy,
{
	value.sort_by(order);
	let middle = value.len().saturating_sub(1).div_euclid(2);

	value
		.first()
		.zip(value.get(middle))
		.zip(value.last())
		.map(|((min, median), max)| Spread {
			max: *max,
			median: *median,
			min: *min,
		})
}
