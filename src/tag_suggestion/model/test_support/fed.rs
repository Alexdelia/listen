use serde_json::json;

use crate::tag_suggestion::model::log::Log;

fn said(msg: &str) -> String {
	format!("@nix {}", json!({"action": "msg", "msg": msg}))
}

fn listed(name: &str) -> String {
	said(&format!("  /nix/store/0000000000000000-{name}"))
}

pub(in crate::tag_suggestion::model) fn planned(build: &[&str], fetch: &[&str]) -> Log {
	let mut log = Log::default();
	log.feed(&said("these derivations will be built:"));
	for name in build {
		log.feed(&listed(&format!("{name}.drv")));
	}
	log.feed(&said("these paths will be fetched:"));
	for name in fetch {
		log.feed(&listed(name));
	}

	log
}

pub(in crate::tag_suggestion::model) fn told(said_list: &[&str]) -> Log {
	let mut log = Log::default();
	for msg in said_list {
		log.feed(&said(msg));
	}

	log
}
