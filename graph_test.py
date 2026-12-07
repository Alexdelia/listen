import io
import runpy
import subprocess
from datetime import datetime
from pathlib import Path
from typing import TYPE_CHECKING

import matplotlib.pyplot as plt
import pytest
from matplotlib.dates import date2num

import graph

if TYPE_CHECKING:
	from collections.abc import Generator

LOG = (
	b"c3 2025-03-02 1740900000\n"
	b"c2 2025-03-02 1740890000\n"
	b"c1 2025-01-10 1736500000\n"
	b"c0 2024-06-01 1717200000\n"
)
LISTING = {
	"c3:listen.ron": b"(\n" + b"e\n" * 30 + b")\n",
	"c1:listen.ron": b"(\n" + b"e\n" * 50 + b")",
	"c0:listen.ron": b"(\n" + b"e\n" * 20 + b")\n",
}


class FakeRun:
	def __init__(self) -> None:
		self.call_list: list[tuple[list[str], dict[str, object]]] = []

	def __call__(
		self, argument: list[str], **option: object
	) -> subprocess.CompletedProcess[bytes]:
		self.call_list.append((argument, option))
		if argument[1] == "log":
			return subprocess.CompletedProcess(argument, 0, LOG)
		return subprocess.CompletedProcess(argument, 0, LISTING[argument[2]])


def day(text: str) -> datetime:
	return datetime.fromisoformat(text)


class Tick:
	def __init__(self, value_list: list[float]) -> None:
		self.value = iter(value_list)

	def __call__(self) -> float:
		return next(self.value)


def world(run: FakeRun, out: io.StringIO, elapsed: Tick) -> graph.World:
	return graph.World(
		run=run, elapsed=elapsed, today=lambda: day("2025-03-12T15:04"), out=out
	)


def listing(recording: int, *, last_newline: bool) -> bytes:
	return b"(\n" + b"e\n" * recording + (b")\n" if last_newline else b")")


@pytest.fixture(autouse=True)
def agg() -> Generator[None]:
	plt.switch_backend("Agg")
	plt.close("all")
	with plt.rc_context():
		yield


def test_the_datapoint_parsing_keeps_the_first_commit_per_day_oldest_first() -> None:
	assert graph.first_of_day(LOG.decode()) == [
		("c0", "2024-06-01", "1717200000"),
		("c1", "2025-01-10", "1736500000"),
		("c3", "2025-03-02", "1740900000"),
	]


def test_the_git_log_and_show_argv_are_the_ones_the_shell_pipeline_ran() -> None:
	run = FakeRun()
	graph.history(run)
	assert run.call_list == [
		(
			["git", "log", "--format=%H %cs %ct", "--", "listen.ron"],
			{"capture_output": True, "check": False},
		),
		(["git", "show", "c0:listen.ron"], {"capture_output": True, "check": False}),
		(["git", "show", "c1:listen.ron"], {"capture_output": True, "check": False}),
		(["git", "show", "c3:listen.ron"], {"capture_output": True, "check": False}),
	]


def test_the_history_is_the_line_count_per_day_oldest_first() -> None:
	assert graph.history(FakeRun()) == [
		(day("2024-06-01"), 4),
		(day("2025-01-10"), 9),
		(day("2025-03-02"), 30),
	]


def test_the_line_count_is_the_newline_count_minus_two() -> None:
	recording = 7
	after = graph.NEW_FORMAT_TIMESTAMP + 1
	count = graph.recording_count(listing(recording, last_newline=True), after)
	assert count == recording


def test_a_last_line_without_a_newline_is_not_counted() -> None:
	recording = 7
	after = graph.NEW_FORMAT_TIMESTAMP + 1
	count = graph.recording_count(listing(recording, last_newline=False), after)
	assert count == recording - 1


def test_the_count_is_divided_by_five_at_the_format_timestamp() -> None:
	recording = 20
	at = graph.NEW_FORMAT_TIMESTAMP
	count = graph.recording_count(listing(recording, last_newline=True), at)
	assert count == recording // 5


def test_the_count_is_divided_by_five_before_the_format_timestamp() -> None:
	recording = 20
	before = graph.NEW_FORMAT_TIMESTAMP - 1
	count = graph.recording_count(listing(recording, last_newline=True), before)
	assert count == recording // 5


def test_the_count_is_kept_after_the_format_timestamp() -> None:
	recording = 22
	after = graph.NEW_FORMAT_TIMESTAMP + 1
	count = graph.recording_count(listing(recording, last_newline=True), after)
	assert count == recording


def test_the_timer_writes_start_and_elapsed_lines() -> None:
	out = io.StringIO()
	with graph.timer("step", world(FakeRun(), out, Tick([1.0, 3.5]))):
		out.write("inside\n")
	assert out.getvalue() == (
		"\x1b[1;32mstep\x1b[0m start\n"
		"inside\n"
		"\x1b[1;32mstep\x1b[0m: \x1b[1;35m2.500\x1b[22ms\x1b[0m\n"
	)


def test_the_average_is_the_last_count_over_the_days_since_the_first() -> None:
	first = day("2025-01-01")
	assert graph.average(40, first, day("2025-01-11T18:30")) == (10, 4.0)


def test_the_average_is_zero_when_no_day_has_passed() -> None:
	first = day("2025-01-01")
	assert graph.average(40, first, day("2025-01-01T09:00")) == (0, 0.0)


def test_x_ticks_keep_only_the_ones_thirty_days_or_more_from_both_edges() -> None:
	first = day("2025-01-01")
	last = day("2025-12-31")
	tick_list = [
		date2num(day("2025-01-31")),
		date2num(day("2025-02-01")),
		date2num(day("2025-06-01")),
		date2num(day("2025-12-01")),
		date2num(day("2025-11-30")),
	]
	assert graph.x_tick(tick_list, first, last) == [
		first,
		day("2025-02-01"),
		day("2025-06-01"),
		day("2025-11-30"),
		last,
	]


def test_y_ticks_drop_those_within_a_hundred_of_the_max() -> None:
	tick_list = [0.0, 100.0, 200.0, 249.0, 250.0, 300.0]
	assert graph.y_tick(tick_list, 350) == [0.0, 100.0, 200.0, 249.0, 350]


def test_the_plot_is_written_as_svg(tmp_path: Path) -> None:
	path = tmp_path / "history.svg"
	graph.plot(graph.history(FakeRun()), day("2025-03-12"), path)
	assert path.read_text().startswith("<?xml")


def test_the_run_times_every_step_and_writes_the_graph(tmp_path: Path) -> None:
	out = io.StringIO()
	path = tmp_path / "history.svg"
	graph.main(world(FakeRun(), out, Tick([float(i) for i in range(10)])), path)
	assert path.read_text().startswith("<?xml")
	assert [line.split("\x1b[0m")[0] for line in out.getvalue().splitlines()] == [
		"\x1b[1;32mgraph.py",
		"\x1b[1;32mdata extraction",
		"\x1b[1;32mgit log",
		"\x1b[1;32mgit log",
		"\x1b[1;32mline count",
		"\x1b[1;32mline count",
		"\x1b[1;32mdata extraction",
		"\x1b[1;32mgraph plotting",
		"\x1b[1;32mgraph plotting",
		"\x1b[1;32mgraph.py",
	]


def test_the_script_writes_history_svg_in_the_working_directory(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
	monkeypatch.chdir(tmp_path)
	monkeypatch.setattr(subprocess, "run", FakeRun())
	runpy.run_path(str(Path(graph.__file__)), run_name="__main__")
	assert (tmp_path / "history.svg").read_text().startswith("<?xml")
	assert "graph plotting" in capsys.readouterr().out
