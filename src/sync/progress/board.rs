use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget};

use crate::{bar::template, sync::channel::Action};

use super::{
	count::Count,
	stage::{SHOWN, Stage},
};

pub(super) struct Staged {
	pub bar: ProgressBar,
	pub stage: Stage,
}

pub(super) struct Board {
	pub multi: MultiProgress,
	pub staged_list: Vec<Staged>,
}

impl Board {
	fn fetched(&self, moved: Stage) {
		for stage in [Stage::Fetch, Stage::Download, Stage::Metadata] {
			self.of(stage).for_each(ProgressBar::tick);
		}
		self.inc(moved, 1);
	}

	pub(super) fn finished(&self) {
		for staged in &self.staged_list {
			if staged.bar.length().is_some_and(|total| total > 0) {
				staged.bar.finish();
			}
		}
	}

	fn inc(&self, stage: Stage, delta: u64) {
		self.of(stage).for_each(|bar| bar.inc(delta));
	}

	pub(super) fn moved(&self, action: &Action) {
		match *action {
			Action::FetchMusicBrainz => self.fetched(Stage::Fetch),
			Action::FetchStreaming => self.fetched(Stage::Download),
			Action::AddMetadata => self.fetched(Stage::Metadata),
			Action::AddGain => self.inc(Stage::Gain, 1),
			Action::RemoveFile => self.inc(Stage::Remove, 1),
			Action::SyncPlaylist => self.inc(Stage::Playlist, 1),
			Action::ReadTag => self.of(Stage::Playlist).for_each(ProgressBar::tick),
			Action::SubmitRating(count) => {
				self.inc(Stage::Rating, u64::try_from(count).unwrap_or_default());
			}
		}
	}

	pub(super) fn new(total: Count, target: ProgressDrawTarget) -> miette::Result<Self> {
		let multi = MultiProgress::with_draw_target(target);

		SHOWN
			.iter()
			.map(|&stage| added(&multi, stage, stage.total(total)))
			.collect::<miette::Result<Vec<_>>>()
			.map(|staged_list| Self { multi, staged_list })
	}

	fn of(&self, stage: Stage) -> impl Iterator<Item = &ProgressBar> {
		self.staged_list
			.iter()
			.filter(move |staged| staged.stage == stage)
			.map(|staged| &staged.bar)
	}

	pub(super) fn suspend<T>(&self, work: impl FnOnce() -> T) -> T {
		self.multi.suspend(work)
	}
}

fn added(multi: &MultiProgress, stage: Stage, total: usize) -> miette::Result<Staged> {
	template(stage.title(), stage.color()).map(|style| {
		let bar =
			multi.add(ProgressBar::new(u64::try_from(total).unwrap_or_default()).with_style(style));

		if total > 0 {
			bar.tick();
		}

		Staged { bar, stage }
	})
}
