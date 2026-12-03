use std::{
	ffi::OsString,
	path::{Path, PathBuf},
};

use crate::location::{cache_home_by, path, root};

fn os(value: &str) -> OsString {
	OsString::from(value)
}

#[test]
fn an_absolute_xdg_cache_home_wins_over_home() {
	assert_eq!(
		cache_home_by(Some(os("/xdg/cache")), Some(os("/home/me"))).expect("a cache home"),
		PathBuf::from("/xdg/cache")
	);
}

#[test]
fn a_relative_xdg_cache_home_is_ignored() {
	assert_eq!(
		cache_home_by(Some(os("relative/cache")), Some(os("/home/me"))).expect("a cache home"),
		PathBuf::from("/home/me/.cache")
	);
}

#[test]
fn an_empty_xdg_cache_home_is_ignored() {
	assert_eq!(
		cache_home_by(Some(os("")), Some(os("/home/me"))).expect("a cache home"),
		PathBuf::from("/home/me/.cache")
	);
}

#[test]
fn home_falls_back_to_its_dot_cache() {
	assert_eq!(
		cache_home_by(None, Some(os("/home/me"))).expect("a cache home"),
		PathBuf::from("/home/me/.cache")
	);
}

#[test]
fn no_xdg_cache_home_and_no_home_cannot_locate_a_cache_directory() {
	for home in [None, Some(os(""))] {
		let error = cache_home_by(None, home).expect_err("no cache home");

		assert_eq!(error.to_string(), "cannot locate a cache directory");
		assert_eq!(
			error.help().expect("a help").to_string(),
			"set XDG_CACHE_HOME or HOME"
		);
	}
}

#[test]
fn the_root_is_the_app_directory_of_the_cache_home() {
	let root = root().expect("the environment locates a cache directory");

	assert!(root.is_absolute());
	assert!(root.ends_with("declarative_listen"));
}

#[test]
fn a_cache_path_joins_subdir_name_and_extension_under_the_root() {
	let root = root().expect("a root");
	let path = path("sub", "name", "ext").expect("a path");

	assert_eq!(path, root.join("sub").join("name.ext"));
	assert_eq!(path.extension(), Some(Path::new("ext").as_os_str()));
}
