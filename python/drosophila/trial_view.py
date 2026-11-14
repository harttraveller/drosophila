"""The live terminal display of `drosophila test`."""

from collections import deque
from typing import ClassVar

from rich.text import Text
from textual import events
from textual.app import App, ComposeResult
from textual.binding import Binding, BindingType
from textual.containers import Container, Vertical, VerticalScroll
from textual.widgets import Footer, Static

from drosophila.trial import Frame, Grid, Trial

BAR = 32
"""The width of a firing-rate bar, in characters."""
FULL_SCALE = 100.0
"""The firing rate, in spikes per second per neuron, that fills a bar."""
HISTORY = 100
"""How many stretches the raster shows."""


SHADES: list[tuple[float, str]] = [
    (30.0, "bold #b6ff8a"),
    (10.0, "#5fd93d"),
    (2.0, "#2f9a2f"),
    (0.0, "#1f5a26"),
]
"""The colour of a grid cell by its firing rate: the first entry whose rate, in spikes
per second per neuron, the cell exceeds. A cell that did not fire is dark grey."""
QUIET = "#3a3a3a"
SIDE_BY_SIDE = 114
"""The terminal width, in characters, from which the grid fits beside the rate bars."""


def shade(rate: float) -> str:
    """The colour of a grid cell firing at `rate`."""
    return next((style for above, style in SHADES if rate > above), QUIET)


def grid_text(grid: Grid, rates: list[float | None]) -> Text:
    """The activity picture: one dot per occupied cell, coloured by its firing rate."""
    text = Text()
    for row in range(grid.height):
        for rate in rates[row * grid.width : (row + 1) * grid.width]:
            if rate is None:
                text.append(" ")
            else:
                text.append("•", style=shade(rate))
        text.append("\n")
    return text


def bar(rate: float) -> str:
    """A bar whose length grows with the square root of the rate, so that the few
    spikes per second of a quiet region and the hundreds of a driven one both show."""
    filled = round(BAR * min(1.0, (rate / FULL_SCALE) ** 0.5))
    return "█" * filled + "·" * (BAR - filled)


def rates_text(names: list[str], frame: Frame) -> Text:
    width = max(len(name) for name in names)
    text = Text()
    for name in names:
        rate = frame.rates[name]
        text.append(f"{name:<{width}}  ", style="bold")
        text.append(bar(rate), style="green" if rate > 0 else "dim")
        text.append(f" {rate:8.2f} Hz\n")
    return text


class TrialView(App[bool]):
    """Runs a trial and shows its activity as it happens. Returns whether the brain
    produced any spikes."""

    CSS = """
    Static { padding: 0 1; }
    #summary { background: $boost; }
    .title { text-style: bold; color: $accent; padding-top: 1; }
    #top { layout: horizontal; height: auto; }
    #top Vertical { width: auto; height: auto; }
    #top Static { width: auto; height: auto; }
    .narrow #top { layout: vertical; }
    """
    BINDINGS: ClassVar[list[BindingType]] = [Binding("q", "quit_trial", "Quit")]

    def __init__(self, trial: Trial, seconds: float) -> None:
        super().__init__()
        self.trial = trial
        self.seconds = seconds
        self.columns: deque[list[bool]] = deque(maxlen=HISTORY)
        self.stopped = False

    def compose(self) -> ComposeResult:
        yield Static(id="summary")
        with VerticalScroll():
            with Container(id="top"):
                with Vertical():
                    yield Static("Mean firing rate per neuron", classes="title")
                    yield Static(id="rates")
                if self.trial.plan.grid:
                    with Vertical():
                        yield Static(
                            "Activity by cell-body position: brain above, nerve cord below",
                            classes="title",
                        )
                        yield Static(id="grid")
            yield Static(
                "Spikes of sampled motor and descending neurons (time runs left to right)",
                classes="title",
            )
            yield Static(id="raster")
        yield Footer()

    def on_resize(self, event: events.Resize) -> None:
        # On a narrow terminal the grid goes under the rate bars instead of beside them.
        self.set_class(event.size.width < SIDE_BY_SIDE, "narrow")

    def on_mount(self) -> None:
        self.show_summary(None)
        grid = self.trial.plan.grid
        if grid:
            # Before the first stretch: the shape of the nervous system, all quiet.
            quiet: list[float | None] = [0.0 if cell else None for cell in grid.cells]
            self.query_one("#grid", Static).update(grid_text(grid, quiet))
        self.run_worker(self.simulate, thread=True)

    def simulate(self) -> None:
        """Runs on its own thread, so the display stays responsive."""
        for frame in self.trial.frames(self.seconds):
            if self.stopped:
                break
            self.call_from_thread(self.show, frame)
        self.call_from_thread(self.show_summary, None, done=True)

    def show_summary(self, frame: Frame | None, done: bool = False) -> None:
        trial, plan = self.trial, self.trial.plan
        index = trial.stage or 0
        stage = plan.stages[index]
        text = Text()
        text.append(f"{plan.dataset}", style="bold")
        text.append("  stimulus ")
        if len(plan.stages) > 1:
            text.append(f"{index + 1} of {len(plan.stages)}, ")
        text.append(stage.name, style="bold")
        text.append(
            f": {len(stage.driven):,} neurons at {plan.rate:g} Hz"
            f"  seed {plan.seed}  kernel {plan.kernel}\n"
        )
        text.append(
            f"time {trial.time / 1000.0:7.3f} of {self.seconds:g} s   "
            f"spikes {trial.spikes:,}   speed {trial.speed:.2f} x real time"
        )
        if frame is not None:
            rate = frame.spikes / (trial.stretch * trial.dt / 1000.0)
            text.append(f"   now {rate:,.0f} spikes/s, {frame.awake:,} neurons awake")
        if len(plan.stages) > 1:
            between = "put to rest" if plan.rest_between else "left as it is"
            text.append(f"\nbefore each stimulus the brain is {between}", style="dim")
        if done:
            verdict = "the brain runs" if trial.spikes > 0 else "NO SPIKES: the brain is silent"
            text.append(f"\ndone: {verdict}. Press q to leave.", style="bold")
        self.query_one("#summary", Static).update(text)

    def show(self, frame: Frame) -> None:
        self.show_summary(frame)
        self.query_one("#rates", Static).update(rates_text(self.trial.names, frame))
        grid = self.trial.plan.grid
        if grid:
            self.query_one("#grid", Static).update(grid_text(grid, frame.grid))
        self.columns.append(frame.raster)
        raster = Text()
        for row, neuron in enumerate(self.trial.sample):
            raster.append(f"{neuron:>7} ", style="dim")
            raster.append("".join("█" if column[row] else "·" for column in self.columns))
            raster.append("\n")
        self.query_one("#raster", Static).update(raster)

    def action_quit_trial(self) -> None:
        self.stopped = True
        self.exit(self.trial.spikes > 0)
