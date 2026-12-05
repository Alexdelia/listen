use async_std::channel::Sender;

#[derive(Debug)]
pub(super) enum Action {
	AddGain,
	AddMetadata,
	FetchMusicBrainz,
	FetchStreaming,
	ReadTag,
	RemoveFile,
	SubmitRating(usize),
	SyncPlaylist,
}

#[derive(Debug)]
pub(super) struct Status {
	pub action: Action,
	pub status: Result<(), miette::Report>,
}

pub(super) async fn report(
	tx: &Sender<Status>,
	action: Action,
	status: Result<(), miette::Report>,
) {
	drop(tx.send(Status { action, status }).await);
}
