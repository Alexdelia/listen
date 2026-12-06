use console::style;
use jiff::{Timestamp, ToSpan as _, civil::Date, tz::Offset};
use listen_clock::{Clock, timestamp};

use crate::{
	declaration::Quality,
	format::{DATE_FORMAT, TIME_FORMAT},
	recommend::recommendation::{Near, Origin},
};

use super::{
	near::{labelled, near_line},
	reader::Reader,
};

struct Island {
	backer: u32,
	listener: u32,
	member: usize,
	plays: u64,
	score: f32,
}

pub(super) fn label(origin: Origin, reader: &Reader<'_>) -> String {
	match origin {
		Origin::CollaborativeFiltering {
			latest_listened_at,
			position: _position,
			score,
		} => collaborative_filtering(score, latest_listened_at, reader.clock),
		Origin::WeeklyExploration {
			position: _position,
			week: _week,
		} => String::new(),
		Origin::ListenCount {
			listen,
			position: _position,
			released,
			user,
		} => listen_count(listen, user, released),
		Origin::Island {
			backer,
			listener,
			member,
			name: _name,
			plays,
			position: _position,
			score,
			stay: _stay,
		} => island(&Island {
			backer,
			listener,
			member,
			plays,
			score,
		}),
		Origin::Forecast {
			expected,
			near,
			position: _position,
			raw,
			redundancy: _redundancy,
			support,
			worth: _worth,
		} => forecast(expected, raw, support, near, reader),
	}
}

fn collaborative_filtering(
	score: f32,
	latest_listened_at: Option<Timestamp>,
	clock: &dyn Clock,
) -> String {
	format!(
		" {:.3}{last}",
		style(&score).yellow(),
		last = latest_listened_at
			.map_or_default(|at| format!(" {}", style(&listened(at, clock)).cyan()))
	)
}

fn listen_count(listen: u64, user: u64, released: Option<Date>) -> String {
	format!(
		" {} {} {} {}{released}",
		style(&listen).magenta(),
		style("listen").dim().magenta(),
		style(&user).cyan(),
		style("user").dim().cyan(),
		released = released
			.map_or_default(|date| format!(" {}", style(&date.strftime(DATE_FORMAT)).yellow()))
	)
}

fn island(island: &Island) -> String {
	format!(
		" {:.3} {} {} {} {} \
		{} {} {} {}",
		style(&island.score).yellow(),
		style(&island.plays).magenta(),
		style("play").dim().magenta(),
		style(&island.listener).cyan(),
		style("listener").dim().cyan(),
		style(&island.backer).blue(),
		style("backer").dim().blue(),
		style(&island.member).green(),
		style("seed").dim().green()
	)
}

fn forecast(expected: f32, raw: f32, support: u32, near: Vec<Near>, reader: &Reader<'_>) -> String {
	let near_list: Vec<(String, Quality)> = near
		.into_iter()
		.map(|entry| {
			(
				labelled(entry.recording.mbid(), reader.recording),
				entry.quality,
			)
		})
		.collect();

	format!(
		" {:.0} {} {} {} {}{near}",
		style(&expected).yellow(),
		style("expected").dim().yellow(),
		style(format!("raw {raw:.0}")).dim(),
		style(&support).cyan(),
		style("support").dim().cyan(),
		near = near_line(near_list)
	)
}

fn listened(at: Timestamp, clock: &dyn Clock) -> String {
	let recent = Offset::UTC
		.to_datetime(timestamp(clock))
		.checked_sub(1_i32.month())
		.is_ok_and(|cutoff| Offset::UTC.to_datetime(at) >= cutoff);

	let date_str = at.strftime(DATE_FORMAT).to_string();

	if recent {
		let time_str = at.strftime(TIME_FORMAT).to_string();
		format!("{date_str} {time_str}")
	} else {
		date_str
	}
}
