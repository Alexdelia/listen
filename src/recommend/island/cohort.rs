use super::{partition::Island, real, seed::Library};

pub(super) const SIZE: usize = 500;

pub(super) struct Member {
	pub user: i64,
	pub weight: f32,
	pub liked_seed: u32,
}

pub(super) fn of(library: &Library, island: &Island, size: usize) -> Vec<Member> {
	let mut affinity = vec![0.0f32; library.user.len()];
	let mut liked_seed = vec![0u32; library.user.len()];
	let total = real::of(library.user.len());

	for member in &island.member {
		let Some(seed) = library.seed.get(*member) else {
			continue;
		};
		if seed.listener.is_empty() {
			continue;
		}

		if seed.weight() > 0.0 {
			for listener in &seed.listener {
				if let Some(liked_seed) = liked_seed.get_mut(listener.user as usize) {
					*liked_seed += 1;
				}
			}
		}

		let weight = seed.weight() * (total / real::of(seed.listener.len())).ln();
		if weight == 0.0 {
			continue;
		}

		for listener in &seed.listener {
			if let Some(affinity) = affinity.get_mut(listener.user as usize) {
				*affinity += pull(weight, listener.weight);
			}
		}
	}

	let mut member: Vec<Member> = affinity
		.into_iter()
		.enumerate()
		.filter(|(_, weight)| *weight > 0.0)
		.filter_map(|(user, weight)| {
			Some(Member {
				user: *library.user.get(user)?,
				weight,
				liked_seed: *liked_seed.get(user)?,
			})
		})
		.collect();

	member.sort_unstable_by(|a, b| b.weight.total_cmp(&a.weight));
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
