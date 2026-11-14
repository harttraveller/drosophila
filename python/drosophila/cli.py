from drosophila.literal import ConnectomeName, SignPolicyName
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
                    inhibitory and gives modulators and unpredicted neurons no
                    fast effect. FlyWire's signs come with its data.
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


app = cli.build(drosophila)
