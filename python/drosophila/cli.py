from pathlib import Path

from drosophila.literal import (
    ConnectomeName,
    KernelName,
    PresetName,
    SignPolicyName,
    StimulusName,
)
from drosophila.util import cli


class drosophila:
    class data:
        """Manage the required data to run the simulation."""

        @staticmethod
        def download(overwrite: bool = False, flywire: bool = False) -> None:
            """
            Download the datasets necessary to simulate the drosophila brain
            to the local `~/.drosophila` directory.

            Args:
                overwrite (bool): Whether to overwrite existing files.
                flywire (bool): Whether to also download the FlyWire files, which
                    are only needed to validate the simulation against published
                    results.
            """
            from drosophila import data

            data.download(overwrite, show_progress=True, flywire=flywire)

        @staticmethod
        def build(
            *names: ConnectomeName,
            sign: SignPolicyName = "shiu",
            min_contacts: int = 1,
        ) -> None:
            """
            Build graph files, the form of a connectome the simulation loads, from
            the downloaded datasets into `~/.drosophila/graphs`.

            Args:
                names (ConnectomeName): The connectomes to build. With none given,
                    every connectome whose datasets are downloaded.
                sign (SignPolicyName): The rule for connection signs in MaleCNS.
                    "shiu" is the published rule; "cautious" makes histamine
                    inhibitory, keeps the connections of modulators apart from
                    the graph the model runs on, and leaves out those of neurons
                    with no transmitter prediction. FlyWire's signs come with
                    its data.
                min_contacts (int): Leave out connections with fewer synaptic
                    contacts than this. 1 keeps every connection.
            """
            import time

            from drosophila import rs
            from drosophila.connectome import connectomes

            if names:
                chosen = [connectomes[name] for name in names]
            else:
                chosen = [c for c in connectomes.values() if c.downloaded]
                for connectome in connectomes.values():
                    if not connectome.downloaded:
                        print(f"Skipped (datasets not downloaded): {connectome.name}")
                if not chosen:
                    raise SystemExit("Nothing to build. Run `drosophila data download` first.")

            for connectome in chosen:
                policy = connectome.policy(sign, min_contacts)
                path = connectome.graph_path(policy)
                start = time.perf_counter()
                manifest = connectome.build(policy)
                seconds = time.perf_counter() - start
                # Opening runs every check on the file, so a build that reports
                # success here has produced a file the simulation will accept.
                graph = rs.GraphFile.open(path)
                print(rs.manifest_summary(manifest))
                print(f"  file      {path}")
                print(f"  file id   {graph.id}")
                print(f"  built in {seconds:.1f} s\n")

        @staticmethod
        def delete() -> None:
            """
            Delete all datasets saved in the local cache path.
            """
            from drosophila import data

            data.delete(verbose=True)

    @staticmethod
    def test(
        seconds: float = 1.0,
        *,
        stimulus: StimulusName = "all",
        connectome: ConnectomeName = "malecns-v1.0",
        preset: PresetName = "shiu",
        rate: float = 150.0,
        neurons: int = 100,
        seed: int = 0,
        kernel: KernelName = "lazy",
        rest: bool = True,
        display: bool = True,
        output: Path | None = None,
    ) -> None:
        """
        Check that the downloaded data runs as a brain: give input to sensory
        neurons, simulate, and show the activity live. Exits with an error if the
        graph file fails its checks or the brain produces no spikes.

        Args:
            seconds (float): How much simulated time to run.
            stimulus (StimulusName): What to drive. "all" gives each of the others
                in turn, for equal shares of the run. A named group: "sugar",
                "bitter" and "water" taste neurons, "light" (photoreceptors),
                "smell" (olfactory receptors) and "loom" (LC4 and LPLC2). "random"
                picks sensory neurons at random.
            connectome (ConnectomeName): Which connectome to run. Its graph file is
                built first if it is not there yet.
            preset (PresetName): Which model runs. "shiu" is the published model
                unchanged; on MaleCNS it does not come back to rest after an
                input. "settled" adds five declared changes under which it does
                (`drosophila.preset`). FlyWire always runs as published.
            rate (float): Input events per second to each driven neuron.
            neurons (int): How many neurons "random" drives.
            seed (int): The same seed gives the same run.
            kernel (KernelName): "lazy" skips neurons that cannot fire; "dense"
                updates every neuron every step and is the reference.
            rest (bool): With "all", whether the brain is put to rest before each
                stimulus after the first, so that each is seen on its own. Without
                it, a stimulus acts on whatever the one before left behind.
            display (bool): Whether to show the live display. Without it, or when
                the output is not a terminal, one line is printed per 100 ms.
            output (Path | None): Where to write the spikes of the motor and
                descending neurons. `~/.drosophila/runs/` if not given.
        """
        import sys

        from drosophila import rs, trial, user
        from drosophila.connectome import MaleCNS, MissingSourceError, connectomes
        from drosophila.preset import PRESETS

        source = connectomes[connectome]
        model = PRESETS[preset] if isinstance(source, MaleCNS) else PRESETS["shiu"]
        policy = model.policy() if isinstance(source, MaleCNS) else source.policy()
        path = source.graph_path(policy)
        try:
            if not path.is_file():
                print(f"Building {path.name} ...")
                source.build(policy)
            # Opening runs every check on the file.
            file = rs.GraphFile.open(path)
            plan = trial.plan(
                file,
                dataset=f"{connectome} ({rs.policy_label(policy)})",
                stimulus=stimulus,
                rate=rate,
                neurons=neurons,
                seed=seed,
                kernel=kernel,
                rest_between=rest,
                model=model.model,
            )
            run = trial.Trial(plan)
        except (MissingSourceError, rs.DataError, trial.TrialError, OSError, ValueError) as error:
            raise SystemExit(f"drosophila test: {error}") from error

        if display and sys.stdout.isatty():
            from drosophila.trial_view import TrialView

            TrialView(run, seconds).run()
        else:
            print(f"{plan.dataset}, graph file id {plan.graph_id[:16]}")
            print(f"seed {seed}; kernel {kernel}; {rate:g} input events per second per neuron")
            if len(plan.stages) > 1:
                between = "put to rest" if rest else "left as it is"
                print(f"{len(plan.stages)} stimuli in turn; the brain is {between} before each")
            spikes = 0
            stage = None
            for frame in run.frames(seconds):
                if frame.stage != stage:
                    stage = frame.stage
                    spikes = 0
                    now = plan.stages[stage]
                    print(f"stimulus {now.name}: {len(now.driven):,} neurons")
                spikes += frame.spikes
                if round(frame.time) % 100 == 0:
                    print(
                        f"  {frame.time / 1000.0:7.3f} s  {spikes:>9,} spikes since the last line  "
                        f"{frame.awake:>7,} neurons awake"
                    )
                    spikes = 0

        if output is None:
            output = user.cache / "runs" / f"test-{connectome}-{stimulus}-seed{seed}.npz"
        run.save(output)
        steps, _ = run.recorded_spikes()
        print(
            f"{run.time / 1000.0:g} s simulated at {run.speed:.2f} x real time: "
            f"{run.spikes:,} spikes, {len(steps):,} of them from the "
            f"{len(plan.recorded):,} motor and descending neurons"
        )
        rates = run.mean_rates()
        for name in trial.POPULATIONS:
            if name in rates:
                print(f"  {name:<22} {rates[name]:8.2f} spikes per second per neuron")
        print(f"spikes written to {output}")
        if run.spikes == 0:
            raise SystemExit("drosophila test: the brain produced no spikes under drive")


app = cli.build(drosophila)
