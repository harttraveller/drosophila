"""The behaviour of the Python API's loop, slots and brain handle, without a kernel.

These began as the prototype's checks (`python/tests/test_prototype.py`, which still
pins down the prototype itself). Since the built-in senses and actions moved onto
the harness of the Rust core, they differ in two ways:

- A built-in sense is checked by the channel values it writes, and a built-in action
  by the actuator channels it reads, not by neurons. The neurons are the harness's
  business and are tested there (`crates/drosophila-core/tests/harness.rs`,
  `test_harness.py`).
- The walking decoder is gone from Python, with its two checks: the harness's own
  decoder is tested in the core.

Every fly here is given a brain without a kernel. The kernel-backed brain has its
own tests in `test_brain.py`.
"""

import math
import time
from itertools import pairwise

import pytest
from drosophila.fly import (
    RANGE,
    ROVER,
    Actions,
    Fly,
    RoverBody,
    _shape,
    _Sink,
)
from drosophila.vocabulary import (
    ACTIONS,
    DNA02,
    DNG62,
    GAP_MV,
    GIANT_FIBER,
    LC4,
    LPLC2,
    MAX_DRIVE_MV,
    MDN,
    MN9,
    SENSES,
    SUGAR,
    TICK_MS,
    Brain,
    Condition,
    Decoder,
    Difference,
    Event,
    LegSpeed,
    Level,
    Loom,
    Looming,
    Model,
    Population,
    ScriptedBrain,
    SelectorError,
    SimRover,
    Switch,
    Taste,
    Term,
    Tilt,
    Touch,
    Walk,
    level_mv,
    mirrored,
)

type Row = dict[str, str | int | None]

ROWS: list[Row] = [
    {"bodyId": 1, "type": "DNa02", "somaSide": "L"},
    {"bodyId": 2, "type": "DNa02", "somaSide": "R"},
    {"bodyId": 3, "type": "LB3b", "subclass": "labellar bristle", "rootSide": "L"},
    {"bodyId": 4, "type": "LC10c-1", "somaSide": "R"},
    {"bodyId": 5, "type": None, "superclass": "vnc_motor", "subclass": "fl", "somaSide": "L"},
]


def run_decoder[T](brain: ScriptedBrain, decoder: Decoder[T], ticks: int) -> list[T]:
    """Advance the brain `ticks` times, stepping the decoder after each, and collect its outputs."""
    outputs: list[T] = []
    for _ in range(ticks):
        brain.advance()
        outputs.append(decoder.step(brain, TICK_MS))
    return outputs


# ---- selectors ---------------------------------------------------------------


def test_selector_resolves_a_pair() -> None:
    assert DNA02.resolve(ROWS) == [1, 2]


def test_selector_resolves_one_side() -> None:
    assert DNA02.resolve(ROWS, side="right") == [2]


def test_selector_falls_back_to_root_side() -> None:
    assert Population("s", {"type": "LB3b"}).resolve(ROWS, side="left") == [3]


def test_selector_regex() -> None:
    assert Population("r", {"type": "~LC10c-[12]"}).resolve(ROWS) == [4]


def test_selector_skips_rows_with_a_null_column() -> None:
    motor = Population("m", {"superclass": "vnc_motor", "subclass": ("fl", "ml")})
    assert motor.resolve(ROWS) == [5]


def test_selector_matching_nothing_raises() -> None:
    with pytest.raises(SelectorError):
        Population("x", {"type": "LC10c"}).resolve(ROWS)


def test_selector_count_drift_raises() -> None:
    one_mdn: Row = {"bodyId": 9, "type": "MDN", "somaSide": "L"}
    with pytest.raises(SelectorError):
        MDN.resolve([*ROWS, one_mdn])


def test_no_channel_selects_by_free_text() -> None:
    channels = (*SENSES.values(), *ACTIONS.values())
    populations = [p for channel in channels for p in channel.populations]
    assert all(isinstance(p.where, dict) and p.where for p in populations)


# ---- brain inputs ------------------------------------------------------------


def test_brain_inputs_add_by_source_and_clear_by_source() -> None:
    brain = Brain()
    brain.drive(LPLC2, 10, side="left", source="a")
    brain.drive(LPLC2, 5, side="left", source="b")
    brain.drive(LPLC2, 2, source="c")
    assert brain.applied(LPLC2, "left").mv == 17
    assert brain.applied(LPLC2, "right").mv == 2

    brain.fire(SUGAR, 50, source="a")
    brain.fire(SUGAR, 120, source="b")
    assert brain.applied(SUGAR).hz == 120  # rates take the maximum, currents the sum

    brain.clear("a")
    assert brain.applied(LPLC2, "left").mv == 7
    assert brain.applied(SUGAR).hz == 120


def test_pulse_expires_by_itself() -> None:
    brain = Brain()
    brain.pulse(LC4, 30, mv=20)
    brain.advance()
    assert brain.applied(LC4).mv == 20
    brain.advance()
    assert brain.applied(LC4).mv == 0


def test_crossed_sides_condition_swaps_inputs() -> None:
    brain = Brain(condition=Condition.SIDES_CROSSED)
    brain.drive(LC4, 9, side="left")
    assert brain.applied(LC4, "right").mv == 9
    assert brain.applied(LC4, "left").mv == 0


def test_channel_values_add_by_source_and_cross_with_the_sides() -> None:
    brain = Brain()
    brain.sense("a", {"flow_yaw.left": 1.0, "taste_labellum.sugar": 0.5})
    brain.sense("b", {"flow_yaw.left": 0.5})
    assert brain.sensed() == {"flow_yaw.left": 1.5, "taste_labellum.sugar": 0.5}
    brain.clear("a")
    assert brain.sensed() == {"flow_yaw.left": 0.5}

    crossed = Brain(condition=Condition.SIDES_CROSSED)
    crossed.sense("a", {"flow_yaw.left": 1.0, "leg_contact.LF": 1.0, "taste_labellum.sugar": 1.0})
    assert crossed.sensed() == {
        "flow_yaw.right": 1.0,
        "leg_contact.RF": 1.0,
        "taste_labellum.sugar": 1.0,
    }
    assert mirrored("odor.right.DM1") == "odor.left.DM1"
    assert mirrored("leg_joint_velocity.RH.femur") == "leg_joint_velocity.LH.femur"
    assert mirrored("walk_drive") == "walk_drive"


def test_brain_checkpoint_restores_time_and_refuses_another_model() -> None:
    brain = Brain()
    brain.advance()
    brain.advance()
    checkpoint = brain.checkpoint()
    brain.advance(100)
    brain.restore(checkpoint)
    assert brain.time_ms == 2 * TICK_MS
    with pytest.raises(ValueError):
        Brain(Model.strandbeest()).restore(checkpoint)


def test_level_mv_maps_zero_to_zero_and_the_rest_above_the_gap() -> None:
    assert level_mv(0) == 0
    assert level_mv(0.01) > GAP_MV
    assert level_mv(2) == MAX_DRIVE_MV


# ---- senses that share a population ------------------------------------------


def test_looming_is_gated_by_growth_and_adds_to_a_range_sense() -> None:
    fly = Fly(brain=Brain())
    fly.sense.add(RANGE)

    def size(side: str) -> float:
        return fly.brain.sensed()[f"loom_size.{side}"]

    fly.step(looming=Looming(Loom(60, 0), Loom(60, 0)))
    assert size("left") == 0  # a large object that is not growing

    fly.step(looming=Looming(Loom(60, 50), Loom()))
    looming = size("left")
    assert looming == pytest.approx(math.radians(60))
    assert fly.brain.sensed()["loom_expansion.left"] == pytest.approx(math.radians(50))

    fly.step(range=2.0)
    assert size("left") == looming  # one range sample has no rate yet

    fly.step(range=1.0)
    assert size("left") > looming  # added, not replaced
    assert size("right") > 0

    fly.step(range=1.0)
    assert size("right") == 0  # a steady range is not an approach


def test_each_built_in_sense_writes_its_channels() -> None:
    fly = Fly(brain=Brain())
    fly.step(
        taste=Taste(sugar=150.0, salt=75.0),
        touch=Touch(1.0, 0.25),
        leg_speed=LegSpeed(-0.5, 2.0),
        tilt=Tilt(roll_rad=math.pi / 4),
        walk_drive=0.5,
    )
    sensed = fly.brain.sensed()
    assert sensed["taste_labellum.sugar"] == pytest.approx(1.0)
    assert sensed["taste_labellum.high_salt"] == pytest.approx(0.5)
    assert (sensed["leg_contact.LH"], sensed["leg_contact.RF"]) == (1.0, 0.25)
    # Speed has no sign for the leg's sensors, and stops at full speed.
    assert sensed["leg_joint_velocity.LM.femur"] == pytest.approx(10.0)
    assert sensed["leg_joint_velocity.RM.femur"] == pytest.approx(20.0)
    # Rolling left deflects the left antenna only.
    assert sensed["antenna_deflection.left"] == pytest.approx(0.5)
    assert sensed["antenna_deflection.right"] == 0
    assert sensed["walk_drive"] == pytest.approx(0.5)


def test_the_built_in_actions_read_the_actuator_channels() -> None:
    brain = ScriptedBrain()
    fly = Fly(brain=brain)
    assert fly.step().walk == Walk()
    brain.act("walk_forward", 0.8)
    brain.act("walk_halt", 0.5)
    brain.act("walk_turn", -0.3)
    brain.act("proboscis_extend", 0.7)
    brain.act("jump", 1.0)
    brain.act("groom.antenna", 1.0)
    out = fly.step()
    assert out.walk.forward == pytest.approx(0.4)  # the brake halves the walk
    assert out.walk.turn == pytest.approx(-0.3)
    assert (out.steer, out.feed, out.escape, out.groom) == (-0.3, 0.7, True, True)


# ---- decoders ----------------------------------------------------------------


def test_level_reads_rate_over_full_scale_and_only_above_rest() -> None:
    brain = ScriptedBrain()
    level = Level(Term(MN9, 1.0, 30.0), tau_ms=20)
    brain.script(MN9, 15)
    assert run_decoder(brain, level, 50)[-1] == pytest.approx(0.5, abs=0.01)

    level.calibrate()
    assert run_decoder(brain, level, 1)[-1] < 0.01


def test_difference_removes_bias_and_fades_when_the_pair_goes_silent() -> None:
    brain = ScriptedBrain()
    turn = Difference(Term(DNA02, 1.0), full_scale_hz=25, tau_ms=20, recenter_s=None)
    brain.script(DNA02, 13, side="left")
    brain.script(DNA02, 9, side="right")
    assert run_decoder(brain, turn, 50)[-1] == pytest.approx(4 / 25, abs=0.01)  # uncalibrated

    turn.calibrate()
    assert run_decoder(brain, turn, 1)[-1] == pytest.approx(0.0, abs=0.01)

    brain.script(DNA02, 38, side="left")
    assert run_decoder(brain, turn, 50)[-1] == pytest.approx(1.0, abs=0.01)  # left up is positive

    brain.script(DNA02, 0)
    assert abs(run_decoder(brain, turn, 50)[-1]) < 1e-6  # silence is not a turn


def test_difference_slow_baseline_absorbs_a_held_turn() -> None:
    brain = ScriptedBrain()
    turn = Difference(Term(DNA02, 1.0), tau_ms=20, recenter_s=1.0)
    brain.script(DNA02, 30, side="left")
    values = run_decoder(brain, turn, 300)
    assert max(values) > 0.5
    assert abs(values[-1]) < 0.05


def test_event_fires_once_per_burst_with_refractory_period_and_veto() -> None:
    brain = ScriptedBrain()
    escape = Event(GIANT_FIBER)
    fired: list[bool] = []
    for tick in range(120):
        bursting = tick < 10 or 30 <= tick < 40 or 70 <= tick < 80
        brain.script(GIANT_FIBER, 150 if bursting else 0)
        if tick == 69:
            escape.veto(400)
        fired.extend(run_decoder(brain, escape, 1))
    # The burst at tick 30 falls in the 1 s refractory period; the one at 70 is vetoed.
    assert [tick for tick, did_fire in enumerate(fired) if did_fire] == [0]


def test_slow_firing_is_not_an_event() -> None:
    brain = ScriptedBrain()
    escape = Event(GIANT_FIBER)
    brain.script(GIANT_FIBER, 20)  # about 2.4 pooled spikes per 50 ms window, under the 4 needed
    assert not any(run_decoder(brain, escape, 100))


def test_switch_has_hysteresis() -> None:
    brain = ScriptedBrain()
    groom = Switch(Level(Term(DNG62, 1.0, 40.0), tau_ms=20), dwell_ms=100)
    states: list[bool] = []
    for tick in range(60):
        hz = 30 if 10 <= tick < 30 else 14 if 30 <= tick < 45 else 0
        brain.script(DNG62, hz)
        states.extend(run_decoder(brain, groom, 1))
    assert not states[9]
    assert states[20]
    assert states[40]  # 14 Hz is 0.35 of full scale: above the off threshold, so it stays on
    assert not states[59]


# ---- sense slots -------------------------------------------------------------


def test_sense_slot_averages_pushed_samples() -> None:
    fly = Fly(brain=Brain())
    fly.sense.tilt(aggregate="mean")
    for roll in (0.0, 0.2, 0.4):
        fly.sense.tilt.push(Tilt(roll, 0.1))
    fly.step()
    held = fly.sense.tilt._held
    assert held is not None
    assert held.roll_rad == pytest.approx(0.2)
    assert held.pitch_rad == pytest.approx(0.1)


def test_sense_slot_times_out_and_clears_its_drive() -> None:
    fly = Fly(brain=Brain())
    calls = 0

    @fly.sense.touch(timeout_ms=100)
    def read_touch() -> Touch | None:
        nonlocal calls
        calls += 1
        return Touch(1, 0) if calls <= 3 else None

    outputs = [fly.step() for _ in range(12)]
    assert outputs[2].lost == ()
    assert outputs[-1].lost == ("touch",)
    assert fly.brain.sensed().get("leg_contact.LF", 0.0) == 0


def test_sense_slot_polls_at_its_own_period_and_reencodes_on_gain_change() -> None:
    fly = Fly(brain=Brain())
    calls = 0

    @fly.sense.leg_speed(every_ms=100)
    def read_leg_speed() -> LegSpeed:
        nonlocal calls
        calls += 1
        return LegSpeed(1, 1)

    fly.run(1)
    assert calls == 10

    fly.sense.leg_speed.gain = 0.5
    fly.step()
    assert fly.brain.sensed()["leg_joint_velocity.LF.femur"] == pytest.approx(10.0)


# ---- action sinks ------------------------------------------------------------


def test_action_sinks_apply_limit_slew_and_period_and_end_at_rest() -> None:
    brain = ScriptedBrain()
    fly = Fly(brain=brain)
    limited: list[Walk] = []
    slewed: list[Walk] = []
    feeds: list[float] = []
    fly.act.walk(limit=0.6, deadband=0.05)(limited.append)
    fly.act.walk(slew=1.0)(slewed.append)
    fly.act.feed(every_ms=100)(feeds.append)
    brain.act("walk_forward", 1.0)
    brain.act("proboscis_extend", 1.0)

    last = fly.run(2)

    assert max(walk.forward for walk in limited[:-1]) == pytest.approx(0.6)
    steps = pairwise(slewed[:-1])
    assert all(after.forward - before.forward <= 0.02 + 1e-9 for before, after in steps)
    assert slewed[60].forward > 0.5
    assert len(feeds) == 20 + 1  # every 100 ms for 2 s, plus the return to rest
    assert limited[-1] == Walk()
    assert feeds[-1] == pytest.approx(0.0)
    assert last.walk == Walk()


def test_deadband_zeroes_small_values_only() -> None:
    sink = _Sink(print, None, 0.05, None, 20.0)
    assert _shape(Walk(0.04, -0.04), sink) == Walk()
    assert _shape(Walk(0.06, 0.5), sink) == Walk(0.06, 0.5)
    assert _shape(0.03, sink) == pytest.approx(0.0)


def test_stop_inside_a_callback_ends_the_run() -> None:
    fly = Fly(brain=ScriptedBrain())
    seen: list[Walk] = []

    @fly.act.walk
    def on_walk(command: Walk) -> None:
        seen.append(command)
        if len(seen) == 5:
            fly.stop()

    fly.run(10)
    assert len(seen) == 6  # five commands, then the return to rest


def test_veto_is_only_for_event_actions() -> None:
    with pytest.raises(TypeError):
        Fly(brain=Brain()).act.walk.veto(10)


# ---- run conditions ----------------------------------------------------------


def test_blank_input_condition_drives_nothing_and_labels_the_output() -> None:
    fly = Fly(brain=Brain(condition=Condition.BLANK_INPUT))
    output = fly.step(touch=Touch(1, 1), taste=Taste(sugar=100))
    assert fly.brain.sensed().get("leg_contact.LF", 0.0) == 0
    assert fly.brain.sensed().get("taste_labellum.sugar", 0.0) == 0
    assert output.condition is Condition.BLANK_INPUT


def test_frozen_input_condition_keeps_the_first_sample() -> None:
    fly = Fly(brain=Brain(condition=Condition.FROZEN_INPUT))
    fly.step(taste=Taste(sugar=100))
    fly.step(taste=Taste(sugar=5))
    assert fly.brain.sensed()["taste_labellum.sugar"] == pytest.approx(100 / 150)


def test_no_input_condition_disconnects_the_senses() -> None:
    fly = Fly(brain=Brain(condition=Condition.NO_INPUT))
    fly.step(taste=Taste(sugar=100))
    assert fly.brain.sensed().get("taste_labellum.sugar", 0.0) == 0


# ---- lifecycle ---------------------------------------------------------------


def scripted_fly() -> Fly:
    brain = ScriptedBrain()
    brain.act("walk_turn", 0.16)
    brain.act("proboscis_extend", 0.4)
    return Fly(brain=brain)


def test_checkpoint_restore_and_replay_reproduce_a_run() -> None:
    fly = scripted_fly()
    recording = fly.record()
    fly.warm_up(1)
    first: list[Actions] = [fly.step(taste=Taste(sugar=10.0 * i)) for i in range(30)]

    checkpoint = fly.checkpoint()
    after = [fly.step() for _ in range(5)]
    fly.restore(checkpoint)
    assert [fly.step() for _ in range(5)] == after

    # Checkpoint/restore also preserves sense-slot and sink state.
    seen_slew: list[float] = []
    fly2 = scripted_fly()
    fly2.act.steer(slew=0.5)(lambda v: seen_slew.append(float(v)))
    fly2.step(taste=Taste(sugar=50.0))
    cp2 = fly2.checkpoint()
    assert fly2.sense.taste._held is not None
    expected_tail: list[float] = []
    seen_slew.clear()
    for _ in range(3):
        fly2.step(taste=Taste(sugar=10.0))
    expected_tail = list(seen_slew)
    fly2.restore(cp2)
    assert fly2.sense.taste._held == Taste(sugar=50.0)
    seen_slew.clear()
    for _ in range(3):
        fly2.step(taste=Taste(sugar=10.0))
    assert seen_slew == expected_tail

    ticks = recording.ticks
    replayed = fly.replay(recording)
    assert len(replayed) == ticks
    assert replayed[50:80] == first  # after the 50 warm-up ticks


def test_reset_returns_the_fly_to_its_initial_state() -> None:
    fly = scripted_fly()
    fly.warm_up(1)
    fly.step(taste=Taste(sugar=100))

    fly.reset()

    assert fly.brain.time_ms == 0
    assert fly._tick == 0
    assert fly.sense.taste._held is None
    assert fly.brain.sensed() == {}
    assert fly.act.feed.value == 0


# ---- real time ---------------------------------------------------------------


def test_realtime_run_keeps_pace_with_the_wall_clock() -> None:
    fly = Fly(brain=Brain())
    start = time.monotonic()
    fly.run(0.5, realtime=True)
    elapsed = time.monotonic() - start
    factor = fly.realtime_factor
    assert factor is not None
    assert 0.45 < elapsed < 0.7
    assert 0.8 < factor <= 1.05


def test_a_slow_loop_runs_slow_and_reports_its_factor() -> None:
    fly = Fly(brain=Brain())

    @fly.act.walk
    def slow_sink(_command: Walk) -> None:
        time.sleep(0.06)

    start = time.monotonic()
    fly.run(0.2, realtime=True)
    elapsed = time.monotonic() - start
    factor = fly.realtime_factor
    assert factor is not None
    assert factor < 0.5
    assert elapsed > 0.55  # nothing was skipped to catch up


# ---- attach, wire, describe --------------------------------------------------


def test_attach_registers_methods_by_channel_name() -> None:
    assert Fly(brain=Brain()).attach(RoverBody(SimRover())) == [
        "tilt",
        "leg_speed",
        "walk",
        "escape",
    ]


def test_wire_applies_per_channel_options() -> None:
    fly = Fly(brain=Brain())
    fly.wire(ROVER, {"rover": RoverBody(SimRover())})
    assert fly.sense.tilt._timeout_ms == 500
    assert fly.act.walk._sinks[0].slew == pytest.approx(2.0)


def test_a_misspelt_channel_is_an_error() -> None:
    misspelt = "tlit"
    with pytest.raises(AttributeError):
        getattr(Fly(brain=Brain()).sense, misspelt)
    with pytest.raises(KeyError):
        Fly(brain=Brain()).step(tlit=1)


def test_engineered_lists_the_model_additions() -> None:
    entries = Fly(brain=Brain(Model.strandbeest())).engineered()
    assert sum(entry.startswith("model:") for entry in entries) == 5
