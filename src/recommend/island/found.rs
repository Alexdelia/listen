use super::{cohort::Member, partition::Island, score::Candidate};

pub(super) struct Found {
	pub candidate: Vec<Vec<Candidate>>,
	pub cohort: Vec<Vec<Member>>,
	pub island: Vec<Island>,
}

impl Found {
	pub(super) fn barren(&self) -> Vec<usize> {
		self.candidate
			.iter()
			.enumerate()
			.filter(|&(_, candidate)| candidate.is_empty())
			.map(|(island, _)| island)
			.collect()
	}

	pub(super) fn live(self) -> Self {
		let mut island = Vec::new();
		let mut cohort = Vec::new();
		let mut candidate = Vec::new();

		for ((one, member), served) in self
			.island
			.into_iter()
			.zip(self.cohort)
			.zip(self.candidate)
			.filter(|pair| !pair.1.is_empty())
		{
			island.push(one);
			cohort.push(member);
			candidate.push(served);
		}

		Self {
			candidate,
			cohort,
			island,
		}
	}

	pub(super) fn seed(&self, barren: &[usize]) -> Vec<usize> {
		barren
			.iter()
			.filter_map(|island| self.island.get(*island))
			.flat_map(|island| island.member.iter().copied())
			.collect()
	}
}
