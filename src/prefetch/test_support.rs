use super::Prefetch;

pub(super) fn scratch(name: &str) -> Prefetch {
	let dir = std::env::temp_dir().join(format!("declarative_listen_prefetch_{name}"));
	let _ = std::fs::remove_dir_all(&dir);

	Prefetch::at(dir)
}
