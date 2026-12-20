use serde::Deserialize;

const PREFIX: &str = "@nix ";
const STORE: &str = "/nix/store/";
const DERIVATION: &str = ".drv";
const LISTED: &str = "  ";

const BUILD: u64 = 105;
const COPY_PATH: u64 = 100;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Line {
	Msg {
		msg: String,
	},
	Start {
		id: u64,
		#[serde(rename = "type")]
		kind: u64,
		#[serde(default)]
		fields: Vec<serde_json::Value>,
	},
	Stop {
		id: u64,
	},
	#[serde(other)]
	Unhandled,
}

#[derive(Clone, Copy)]
enum Section {
	Build,
	Fetch,
}

#[derive(Default)]
pub(in crate::tag_suggestion) struct Log {
	active: Vec<(u64, String)>,
	build: Vec<String>,
	done: u64,
	fetch: Vec<String>,
	said: Vec<String>,
	section: Option<Section>,
}

impl Log {
	pub(super) fn build(&self) -> &[String] {
		&self.build
	}

	pub(super) fn current(&self) -> Option<&str> {
		self.active.last().map(|active| active.1.as_str())
	}

	pub(super) const fn done(&self) -> u64 {
		self.done
	}

	pub(super) fn expected(&self) -> u64 {
		u64::try_from(self.build.len().saturating_add(self.fetch.len())).unwrap_or(u64::MAX)
	}

	pub(super) fn feed(&mut self, raw: &str) {
		let Some(line) = raw
			.strip_prefix(PREFIX)
			.and_then(|json| serde_json::from_str::<Line>(json).ok())
		else {
			return;
		};

		match line {
			Line::Msg { msg } => self.read(msg),
			Line::Start { id, kind, fields } => self.start(id, kind, &fields),
			Line::Stop { id } => self.stop(id),
			Line::Unhandled => {}
		}
	}

	pub(super) fn fetch(&self) -> &[String] {
		&self.fetch
	}

	fn read(&mut self, msg: String) {
		if let Some(section) = header(&msg) {
			self.section = Some(section);
			return;
		}

		if let (Some(section), Some(path)) = (self.section, msg.strip_prefix(LISTED)) {
			match section {
				Section::Build => self.build.push(name(path)),
				Section::Fetch => self.fetch.push(name(path)),
			}
			return;
		}

		self.section = None;
		self.said.push(msg);
	}

	pub(super) fn said(&self) -> &[String] {
		&self.said
	}

	fn start(&mut self, id: u64, kind: u64, fields: &[serde_json::Value]) {
		if kind != BUILD && kind != COPY_PATH {
			return;
		}

		let path = fields
			.first()
			.and_then(serde_json::Value::as_str)
			.unwrap_or_default();
		self.active.push((id, name(path)));
	}

	fn stop(&mut self, id: u64) {
		let before = self.active.len();
		self.active.retain(|active| active.0 != id);
		if self.active.len() < before {
			self.done = self.done.saturating_add(1);
		}
	}
}

fn header(msg: &str) -> Option<Section> {
	if msg.ends_with(" will be built:") {
		return Some(Section::Build);
	}

	let announces = msg.starts_with("these ") || msg.starts_with("this ");

	(announces && msg.contains(" will be fetched")).then_some(Section::Fetch)
}

pub(super) fn name(path: &str) -> String {
	let trimmed = path.trim();
	let base = trimmed.strip_prefix(STORE).unwrap_or(trimmed);
	let named = base.split_once('-').map_or(base, |(_, rest)| rest);

	named.strip_suffix(DERIVATION).unwrap_or(named).to_owned()
}
