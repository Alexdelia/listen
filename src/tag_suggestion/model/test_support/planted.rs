use std::{
	fs::{self, File},
	path::Path,
};

use crate::tag_suggestion::model::{
	build::{PROGRAM, fingerprint},
	weights::FILE,
};

pub(in crate::tag_suggestion) fn plant_runtime(model: &Path, stamp: &str) {
	let program = model.join("runtime").join(PROGRAM);
	listen_cache::prepare(&program).expect("the runtime dir is made");
	fs::write(&program, b"#!/bin/sh").expect("the program is planted");
	fs::write(model.join("runtime.hash"), stamp).expect("the stamp is planted");
}

pub(in crate::tag_suggestion) fn plant_weights(model: &Path) {
	let dir = model.join("weights");
	fs::create_dir_all(&dir).expect("the weights dir is made");
	for (name, size) in FILE {
		File::create(dir.join(name))
			.and_then(|file| file.set_len(size))
			.expect("the weight is planted at its size");
	}
}

pub(in crate::tag_suggestion) fn plant_model(model: &Path) {
	plant_runtime(model, &fingerprint());
	plant_weights(model);
}
