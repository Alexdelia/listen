use chrono::{DateTime, Months, Utc};
use console::style;

use super::super::recommendation::{Origin, Recommendation};
use crate::{
	declaration::{Q, Source},
	format::{DATE_FORMAT, TIME_FORMAT, q_style, url},
	library,
};

pub(super) fn render(index: usize, recommendation: &Recommendation) -> String {
	format!(
		"{} {source} {}\n\
		{}{label}",
		style(&index).bold().magenta(),
		style(&recommendation.origin.position()).dim().magenta(),
		url(&format!(
			"https://musicbrainz.org/recording/{}",
			recommendation.mbid
		)),
		source = recommendation.origin.source(),
		label = label(&recommendation.origin)
	)
}

pub(super) fn label(origin: &Origin) -> String {
	match origin {
		Origin::CollaborativeFiltering {
			score,
			latest_listened_at,
			..
		} => format!(
			" {:.3}{last}",
			style(&score).yellow(),
			last = latest_listened_at
				.map(|at| format!(" {}", style(&listened(at)).cyan()))
				.unwrap_or_default()
		),
		Origin::WeeklyExploration { .. } => String::new(),
		Origin::ListenCount {
			listen,
			user,
			released,
			..
		} => format!(
			" {} {} {} {}{released}",
			style(&listen).magenta(),
			style("listen").dim().magenta(),
			style(&user).cyan(),
			style("user").dim().cyan(),
			released = released
				.map(|date| format!(" {}", style(&date.format(DATE_FORMAT)).yellow()))
				.unwrap_or_default()
		),
		Origin::Island {
			member,
			score,
			backer,
			listener,
			plays,
			..
		} => format!(
			" {:.3} {} {} {} {} \
			{} {} {} {}",
			style(&score).yellow(),
			style(&plays).magenta(),
			style("play").dim().magenta(),
			style(&listener).cyan(),
			style("listener").dim().cyan(),
			style(&backer).blue(),
			style("backer").dim().blue(),
			style(&member).green(),
			style("seed").dim().green()
		),
		Origin::Forecast {
			expected,
			raw,
			support,
			near,
			..
		} => format!(
			" {:.0} {} {} {} {}{near}",
			style(&expected).yellow(),
			style("expected").dim().yellow(),
			style(format!("raw {raw:.0}")).dim(),
			style(&support).cyan(),
			style("support").dim().cyan(),
			near = near_line(
				&near
					.iter()
					.map(|near| (labelled(near.recording.0), near.q))
					.collect::<Vec<_>>()
			)
		),
	}
}

fn labelled(mbid: Source) -> String {
	let label = library::tag::label(mbid);

	if label.is_empty() {
		return mbid.to_string();
	}

	label
}

pub(super) fn near_line(near: &[(String, Q)]) -> String {
	if near.is_empty() {
		return String::new();
	}

	let shown: Vec<String> = near
		.iter()
		.map(|(label, q)| format!("{label} {}", q_style(*q).apply_to(format!("q{q}"))))
		.collect();

	format!(
		"\n{} {}",
		style("near").dim(),
		shown.join(&format!("{} ", style(",").dim()))
	)
}

fn listened(at: DateTime<Utc>) -> String {
	let recent = Utc::now()
		.checked_sub_months(Months::new(1))
		.is_some_and(|cutoff| at >= cutoff);

	let date_str = at.format(DATE_FORMAT).to_string();

	if recent {
		let time_str = at.format(TIME_FORMAT).to_string();
		format!("{date_str} {time_str}")
	} else {
		date_str
	}
}
