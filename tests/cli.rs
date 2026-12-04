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
		let call = Call::new(BIN)
			.argument_list(argument)
			.dir(&scratch.0)
			.stdout(Stream::Piped)
			.stderr(Stream::Piped);

		System.output(&call).unwrap()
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
}
