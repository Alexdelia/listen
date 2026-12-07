use clap::{ValueEnum, builder::PossibleValue};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum RecommendSort {
	Newest,
	Popularity,
}

impl ValueEnum for RecommendSort {
	fn to_possible_value(&self) -> Option<PossibleValue> {
		Some(match *self {
			Self::Newest => PossibleValue::new("newest")
				.help("the most recently released recording first, an undated one last"),
			Self::Popularity => {
				PossibleValue::new("popularity").help("the most listened recording first")
			}
		})
	}

	fn value_variants<'variant>() -> &'variant [Self] {
		&[Self::Popularity, Self::Newest]
	}
}
