"""The kernel-backed brain, and a `Fly` running on it.

These need the MaleCNS datasets and are skipped without them. The graph files are
built into a directory of the test session, not into `~/.drosophila`.
"""

from collections.abc import Iterator

import pytest
from drosophila import brain as kernel_brain
from drosophila import connectome, preset
from drosophila.brain import KernelBrain, policy_of
from drosophila.fly import Fly
from drosophila.vocabulary import (
    DNA02,
    GIANT_FIBER,
    HS,
    LC4,
    MN9,
    SUGAR,
    Condition,
    Graph,
    Loom,
    Looming,
    Model,
    Population,
    SelectorError,
    Signs,
    Taste,
)


@pytest.fixture(scope="module", autouse=True)
def graphs(tmp_path_factory: pytest.TempPathFactory) -> Iterator[None]:
    if not connectome.malecns.downloaded:
        pytest.skip("malecns-v1.0: source datasets not downloaded")
    with pytest.MonkeyPatch.context() as patch:
        patch.setattr(connectome, "graphs_directory", tmp_path_factory.mktemp("graphs"))
        patch.setattr(kernel_brain, "_files", {})
        yield


def test_a_model_maps_to_a_build_policy() -> None:
    assert policy_of(Model.shiu()) == preset.SHIU.policy()
    assert policy_of(Model.settled()) == preset.SETTLED.policy()
    other = policy_of(Model(signs=Signs(histamine=-1), graph=Graph("typed", 3)))
    assert '"neurons":"typed","min_contacts":3' in other
    assert '"name":"model-' in other and '"histamine":-1' in other
    assert '"dopamine":1' in other
    with pytest.raises(NotImplementedError, match="threshold_gap_mv"):
        policy_of(Model.strandbeest())
    with pytest.raises(NotImplementedError, match="excitatory_gain"):
        policy_of(Model(excitatory_gain=2.0))


def test_populations_resolve_to_the_neurons_the_prototype_counted() -> None:
    brain = KernelBrain(Model.settled())
    assert (brain.size(SUGAR), brain.size(SUGAR, "left"), brain.size(MN9, "right")) == (34, 17, 1)
    assert brain.size(LC4, "left") + brain.size(LC4, "right") == brain.size(LC4) == 126
    regex = Population("sweet by pattern", {"type": "~LB3[bc]", "subclass": "labellar bristle"})
    assert brain.rows(regex).tolist() == brain.rows(SUGAR).tolist()
    with pytest.raises(SelectorError, match="expected 99 neurons, found 34"):
        brain.rows(Population("drifted", SUGAR.where, 99))
    with pytest.raises(SelectorError, match="matches no neurons"):
        brain.rows(Population("nothing", {"type": "NoSuchType"}))


def test_sugar_reaches_the_motor_neuron_and_changes_to_the_network_show() -> None:
    def fed(prepare: str = "") -> tuple[float, float]:
        brain = KernelBrain(Model.settled(), seed=4)
        if prepare == "silence":
            brain.silence(SUGAR)
        if prepare == "mute":
            brain.mute(MN9)
        if prepare == "deaf":
            brain.clamp(MN9)
        brain.fire(SUGAR, 150.0)
        for _ in range(25):
            brain.advance()
        return brain.spikes(SUGAR), brain.spikes(MN9)

    sugar, motor = fed()
    # 34 neurons at 150 events per second for half a second.
    assert 2000 < sugar < 3100
    assert motor > 8
    # The sugar neurons hear a little from the network too, so their own count
    # moves by a few spikes when the network downstream of them changes.
    silenced_sugar, silenced_motor = fed("silence")
    assert silenced_sugar == pytest.approx(sugar, rel=0.02), "a silenced population still fires"
    assert silenced_motor == 0, "and nobody hears it"
    assert fed("mute")[1] == 0, "a muted population does not fire at all"
    assert fed("deaf")[1] == 0, "a clamped population ignores the network"

    brain = KernelBrain(Model.settled())
    with pytest.raises(NotImplementedError, match="use gain"):
        brain.scale(MN9, 0.5)
    quiet = KernelBrain(Model.settled())
    for _ in range(10):
        quiet.advance()
    assert quiet.spikes(MN9) == 0 and quiet.time_ms == pytest.approx(200.0)


def test_checkpoint_restore_and_reset_reproduce_a_run() -> None:
    brain = KernelBrain(Model.settled(), seed=2)
    brain.fire(SUGAR, 150.0)
    for _ in range(10):
        brain.advance()
    saved = brain.checkpoint()
    at_save = (brain.spikes(SUGAR), brain.spikes(MN9))

    def onward() -> tuple[float, float]:
        for _ in range(15):
            brain.advance()
        return brain.spikes(SUGAR), brain.spikes(MN9)

    first = onward()
    brain.clear("user")
    brain.pulse(MN9, 40.0, mv=25.0)
    brain.advance()
    brain.restore(saved)
    assert (brain.spikes(SUGAR), brain.spikes(MN9)) == at_save
    assert brain.time_ms == pytest.approx(200.0)
    assert onward() == first

    brain.reset()
    assert (brain.time_ms, brain.spikes(SUGAR)) == (0.0, 0.0)
    brain.fire(SUGAR, 150.0)
    for _ in range(25):
        brain.advance()
    assert (brain.spikes(SUGAR), brain.spikes(MN9)) == first, "the same seed, the same run"
    brain.reset(seed=3)
    brain.fire(SUGAR, 150.0)
    for _ in range(25):
        brain.advance()
    assert (brain.spikes(SUGAR), brain.spikes(MN9)) != first

    with pytest.raises(ValueError, match="different model"):
        KernelBrain(Model.shiu()).restore(saved)


def test_a_held_current_and_crossed_sides() -> None:
    def turn(condition: Condition) -> tuple[float, float]:
        brain = KernelBrain(Model.settled(), condition=condition)
        brain.drive(HS, 25.0, side="left")
        for _ in range(15):
            brain.advance()
        return brain.spikes(DNA02, side="left"), brain.spikes(DNA02, side="right")

    left, right = turn(Condition.INTACT)
    assert left + right > 0
    crossed_left, crossed_right = turn(Condition.SIDES_CROSSED)
    # The same drive on the other side: the response goes with it.
    assert (left > right) != (crossed_left > crossed_right)
    assert turn(Condition.EDGES_REMOVED) == (0.0, 0.0)
    assert turn(Condition.RECURRENCE_OFF) == (0.0, 0.0)


def test_a_fly_on_the_kernel_feeds_on_sugar_and_escapes_a_loom() -> None:
    fly = Fly(Model.settled(), seed=1)
    assert isinstance(fly.brain, KernelBrain)
    fly.warm_up(0.2)
    assert fly.step().feed == pytest.approx(0.0)

    levels = [fly.step(taste=Taste(sugar=150.0)).feed for _ in range(30)]
    assert levels[-1] > 0.3, levels[-1]
    after = [fly.step(taste=Taste()).feed for _ in range(40)]
    assert after[-1] < 0.05, "the level falls when the sugar is gone"

    escapes = 0
    for _ in range(25):
        loom = Loom(size_deg=60.0, growth_deg_s=200.0)
        escapes += fly.step(looming=Looming(left=loom, right=loom)).escape
    assert escapes >= 1, "a looming object triggers an escape"
    assert fly.brain.spikes(GIANT_FIBER) >= 4

    # The same fly, recorded and replayed: the same actions.
    fly.reset()
    recording = fly.record()
    first = [fly.step(taste=Taste(sugar=150.0)) for _ in range(20)]
    assert fly.replay(recording) == first

    blank = Fly(Model.settled(), condition=Condition.BLANK_INPUT)
    assert max(blank.step(taste=Taste(sugar=150.0)).feed for _ in range(20)) == pytest.approx(0.0)


def test_the_published_model_runs_too() -> None:
    fly = Fly(seed=1)
    assert fly.brain.model == Model.shiu()
    levels = [fly.step(taste=Taste(sugar=150.0)).feed for _ in range(20)]
    assert levels[-1] > 0.5
