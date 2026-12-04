use crate::recommend::count::real;

use super::{partition::Island, seed::Library};

pub(super) const SIZE: usize = 500;

pub(super) struct Member {
	pub liked_seed: u32,
	pub user: i64,
	pub weight: f32,
}

pub(super) fn of(library: &Library, island: &Island, size: usize) -> Vec<Member> {
	let mut affinity = vec![0.0_f32; library.user.len()];
	let mut liked = vec![0_u32; library.user.len()];
	let total = real(library.user.len());

	for seed in island
		.member
		.iter()
		.filter_map(|member| library.seed.get(*member))
		.filter(|seed| !seed.listener.is_empty())
	{
		if seed.weight() > 0.0 {
			for listener in &seed.listener {
				if let Some(count) = slot(&mut liked, listener.user) {
					*count = count.saturating_add(1);
				}
			}
		}

		let weight = seed.weight() * (total / real(seed.listener.len())).ln();
		if weight == 0.0 {
			continue;
		}

		for listener in &seed.listener {
			if let Some(pulled) = slot(&mut affinity, listener.user) {
				*pulled += pull(weight, listener.weight);
			}
		}
	}

	let mut member: Vec<Member> = library
		.user
		.iter()
		.zip(affinity)
		.zip(liked)
		.filter(|&((_, weight), _)| weight > 0.0)
		.map(|((user, weight), liked_seed)| Member {
			liked_seed,
			user: *user,
			weight,
		})
		.collect();

	member.sort_unstable_by(|left, right| right.weight.total_cmp(&left.weight));
	member.truncate(size);

	member
}

fn pull(seed: f32, listener: f32) -> f32 {
	let shared_dislike = seed < 0.0 && listener < 0.0;
	if shared_dislike {
		return 0.0;
	}

	seed * listener
}

fn slot<Value>(list: &mut [Value], user: u32) -> Option<&mut Value> {
	list.get_mut(usize::try_from(user).unwrap_or(usize::MAX))
}
