#[cfg(test)]
mod cli {
	use std::{
		env, fs,
		path::PathBuf,
		process::{self, Output},
	};

	use listen_process::{Call, Run as _, Stream, System};

	const BIN: &str = env!("CARGO_BIN_EXE_declarative_listen");

	struct Scratch(PathBuf);

	impl Scratch {
		fn new(name: &str) -> Self {
			let dir = env::temp_dir().join(format!(
				"declarative_listen_cli_{name}_{pid}",
				pid = process::id()
			));
			fs::create_dir_all(&dir).unwrap();

			Self(dir)
		}
	}

	impl Drop for Scratch {
		fn drop(&mut self) {
			drop(fs::remove_dir_all(&self.0));
		}
	}

	fn run(name: &str, argument: &[&str]) -> Output {
		let scratch = Scratch::new(name);

		System.output(&call(&scratch, argument)).unwrap()
	}

	fn call(scratch: &Scratch, argument: &[&str]) -> Call {
		Call::new(BIN)
			.argument_list(argument)
			.dir(&scratch.0)
			.stdout(Stream::Piped)
			.stderr(Stream::Piped)
	}

	#[test]
	fn help_prints_and_exits_zero() {
		let output = run("help", &["--help"]);

		assert!(output.status.success());
		assert!(
			String::from_utf8(output.stdout)
				.unwrap()
				.contains("Usage: declarative_listen")
		);
	}

	#[test]
	fn completion_prints_the_script_and_exits_zero() {
		let output = run("completion", &["completion", "bash"]);

		assert!(output.status.success());
		assert!(
			String::from_utf8(output.stdout)
				.unwrap()
				.starts_with("_declarative_listen() {")
		);
	}

	#[test]
	fn a_missing_dotenv_exits_non_zero_and_says_so() {
		let output = run("missing", &["missing.ron"]);

		assert!(!output.status.success());
		assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
		assert!(String::from_utf8(output.stderr).unwrap().contains(".env"));
	}

	#[test]
	fn outlier_remembers_the_username_in_the_cache_then_stops_at_the_declaration() {
		let scratch = Scratch::new("outlier");
		let cache = scratch.0.join("cache");

		let output = System
			.output(
				&call(&scratch, &["outlier", "rob"])
					.env("HOME", &scratch.0)
					.env("XDG_CACHE_HOME", &cache),
			)
			.unwrap();

		assert!(!output.status.success());
		assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
		assert!(
			String::from_utf8(output.stderr)
				.unwrap()
				.contains("cannot read listen.ron")
		);
		assert_eq!(
			fs::read_to_string(cache.join("declarative_listen").join("username")).unwrap(),
			"rob"
		);
	}

	#[test]
	fn sync_loads_the_dotenv_then_stops_at_the_declaration_before_the_cache() {
		let scratch = Scratch::new("sync");
		let cache = scratch.0.join("cache");
		fs::write(scratch.0.join(".env"), "").unwrap();

		let output = System
			.output(
				&call(&scratch, &[])
					.env("HOME", &scratch.0)
					.env("XDG_CACHE_HOME", &cache),
			)
			.unwrap();

		assert!(!output.status.success());
		assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
		assert!(
			String::from_utf8(output.stderr)
				.unwrap()
				.contains("cannot read listen.ron")
		);
		assert!(!cache.exists());
	}

	#[test]
	fn sync_stops_at_a_malformed_dotenv_before_the_cache() {
		let scratch = Scratch::new("malformed_dotenv");
		let cache = scratch.0.join("cache");
		fs::write(scratch.0.join(".env"), "NOT A VARIABLE\n").unwrap();

		let output = System
			.output(
				&call(&scratch, &[])
					.env("HOME", &scratch.0)
					.env("XDG_CACHE_HOME", &cache),
			)
			.unwrap();

		assert!(!output.status.success());
		assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
		assert!(String::from_utf8(output.stderr).unwrap().contains(".env: "),);
		assert!(!cache.exists());
	}

	#[test]
	fn refreshing_metadata_stops_without_rsgain_before_the_declaration() {
		let scratch = Scratch::new("refresh_metadata");
		let cache = scratch.0.join("cache");

		let output = System
			.output(
				&call(&scratch, &["--refresh-metadata"])
					.env("HOME", &scratch.0)
					.env("XDG_CACHE_HOME", &cache)
					.env("PATH", ""),
			)
			.unwrap();

		assert!(!output.status.success());
		assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
		assert!(
			String::from_utf8(output.stderr)
				.unwrap()
				.contains("cannot run rsgain"),
		);
		assert!(!cache.exists());
	}
}
