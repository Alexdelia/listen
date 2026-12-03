use std::{ops::ControlFlow, path::Path};

use console::Term;

use crate::{r#match, prompt};

use super::{
	super::{declined, recommendation::Recommendation},
	render::render,
};

pub(in crate::recommend) async fn consider(
	path: &Path,
	index: usize,
	recommendation: &Recommendation,
) -> miette::Result<ControlFlow<()>> {
	let mbid = recommendation.mbid.to_string();
	println!("\n{}", render(index, recommendation));

	let declared = match r#match::run(path, &mbid, true).await {
		Ok(declared) => declared,
		Err(e) => {
			eprintln!("{e:?}");
			r#match::declare(path, &mbid)?
		}
	};

	if !declared {
		declined::add(recommendation.mbid)?;
	}

	println!();
	if prompt::confirm(&Term::stderr(), "continue", true)? {
		Ok(ControlFlow::Continue(()))
	} else {
		Ok(ControlFlow::Break(()))
	}
}
