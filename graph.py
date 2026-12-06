#!/usr/bin/env python3

import subprocess
import sys
import time
from collections.abc import Callable, Generator, Iterable
from contextlib import contextmanager
from dataclasses import dataclass
from datetime import datetime, timedelta
from pathlib import Path
from typing import TextIO

import matplotlib.pyplot as plt
from matplotlib.dates import date2num, num2date

DATA_FILE = "listen.ron"
GRAPH_FILE = "history.svg"

NEW_FORMAT_TIMESTAMP = 1736956035
OLD_FORMAT_LINE_PER_RECORDING = 5
ENCLOSING_LINE_COUNT = 2

EDGE_MARGIN = timedelta(days=30)
TOP_TICK_MARGIN = 100

CONTENT_COLOR = "#d5397b"
TEXT_COLOR = "#cccccc"
TEXT_TYPE_LIST = (
	"text.color",
	"axes.labelcolor",
	"xtick.color",
	"ytick.color",
	"axes.titlecolor",
)

Runner = Callable[..., subprocess.CompletedProcess[bytes]]
History = list[tuple[datetime, int]]


@dataclass(frozen=True)
class World:
	run: Runner
	elapsed: Callable[[], float]
	today: Callable[[], datetime]
	out: TextIO


@contextmanager
def timer(name: str, world: World) -> Generator[None]:
	world.out.write(f"\x1b[1;32m{name}\x1b[0m start\n")
	start = world.elapsed()
	yield
	end = world.elapsed()
	elapsed = end - start
	world.out.write(
		f"\x1b[1;32m{name}\x1b[0m: \x1b[1;35m{elapsed:.3f}\x1b[22ms\x1b[0m\n"
	)


def first_of_day(log: str) -> list[tuple[str, str, str]]:
	seen: set[str] = set()
	datapoint_list: list[tuple[str, str, str]] = []
	for line in log.strip().splitlines():
		commit, date, timestamp = line.split()
		if date not in seen:
			seen.add(date)
			datapoint_list.append((commit, date, timestamp))
	return datapoint_list[::-1]


def git_log(run: Runner) -> list[tuple[str, str, str]]:
	log = run(
		["git", "log", "--format=%H %cs %ct", "--", DATA_FILE],
		capture_output=True,
		check=False,
	).stdout
	return first_of_day(log.decode())


def recording_count(listing: bytes, timestamp: int) -> int:
	count = listing.count(b"\n") - ENCLOSING_LINE_COUNT
	if timestamp <= NEW_FORMAT_TIMESTAMP:
		return count // OLD_FORMAT_LINE_PER_RECORDING
	return count


def line_count(run: Runner, datapoint_list: list[tuple[str, str, str]]) -> History:
	point_list: History = []
	for commit, date, timestamp in datapoint_list:
		listing = run(
			["git", "show", f"{commit}:{DATA_FILE}"], capture_output=True, check=False
		).stdout
		count = recording_count(listing, int(timestamp))
		point_list.append((datetime.fromisoformat(date), count))
	return sorted(point_list, key=lambda point: point[0])


def history(run: Runner) -> History:
	return line_count(run, git_log(run))


def x_tick(
	tick_list: Iterable[float], min_x: datetime, max_x: datetime
) -> list[datetime]:
	min_x_edge = min_x.replace(tzinfo=None) + EDGE_MARGIN
	max_x_edge = max_x.replace(tzinfo=None) - EDGE_MARGIN
	tick_date_list = [num2date(tick).replace(tzinfo=None) for tick in tick_list]
	kept = [tick for tick in tick_date_list if min_x_edge < tick < max_x_edge]
	return [min_x, *kept, max_x]


def y_tick(tick_list: Iterable[float], max_y: int) -> list[float]:
	return [*(tick for tick in tick_list if tick < max_y - TOP_TICK_MARGIN), max_y]


def average(max_y: int, min_x: datetime, today: datetime) -> tuple[int, float]:
	midnight = today.replace(hour=0, minute=0, second=0, microsecond=0)
	total_days = (midnight - min_x).days
	return total_days, max_y / total_days if total_days > 0 else 0.0


def style() -> None:
	for text_type in TEXT_TYPE_LIST:
		plt.rcParams[text_type] = TEXT_COLOR
	plt.rcParams["font.family"] = "monospace"


def draw(x: list[datetime], y: list[int]) -> None:
	day = date2num(x)
	plt.gca().xaxis_date()
	plt.plot(day, y, color=CONTENT_COLOR, alpha=0.5)
	plt.ylabel("recording")
	plt.title(f"recording count in {DATA_FILE} over time")
	plt.gcf().autofmt_xdate(rotation=-45, ha="left")
	plt.fill_between(day, y, color=CONTENT_COLOR, alpha=0.4)
	for spine in plt.gca().spines.values():
		spine.set_visible(False)
	plt.margins(x=0, y=0)
	plt.xlim(day[0], day[-1])
	plt.ylim(y[0], y[-1] + 1)


def tick(x: list[datetime], y: list[int]) -> None:
	plt.xticks(date2num(x_tick(plt.gca().get_xticks(), x[0], x[-1])))
	plt.yticks(y_tick(plt.gca().get_yticks(), y[-1]))
	plt.gca().xaxis.set_label_coords(-0.05, 0.5)
	plt.gca().yaxis.tick_right()
	plt.gca().yaxis.set_label_position("right")


def annotate(total_days: int, mean: float) -> None:
	plt.text(
		0.1,
		0.9,
		f"days: {total_days}\n avg: {mean:.2f}",
		color=TEXT_COLOR,
		transform=plt.gca().transAxes,
		va="top",
		family="monospace",
		linespacing=1.5,
	)


def plot(data: History, today: datetime, path: Path) -> None:
	x = [date for date, _ in data]
	y = [count for _, count in data]
	style()
	draw(x, y)
	tick(x, y)
	annotate(*average(y[-1], x[0], today))
	plt.savefig(
		path,
		format=path.suffix.removeprefix("."),
		transparent=True,
		bbox_inches="tight",
		pad_inches=0,
	)


def extract(world: World) -> History:
	with timer("git log", world):
		datapoint_list = git_log(world.run)
	with timer("line count", world):
		return line_count(world.run, datapoint_list)


def main(world: World, path: Path) -> None:
	with timer(Path(__file__).name, world):
		with timer("data extraction", world):
			data = extract(world)
		with timer("graph plotting", world):
			plot(data, world.today(), path)


if __name__ == "__main__":
	main(
		World(subprocess.run, time.perf_counter, datetime.today, sys.stdout),
		Path(GRAPH_FILE),
	)
