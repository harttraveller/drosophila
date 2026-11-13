from python.drosophila.util import cli


class drosophila:
    class data:
        """Manage the required data to run the simulation."""

        @staticmethod
        def download(overwrite: bool = False) -> None:
            """
            Download all datasets necessary to simulate the drosophila brain
            to the local `~/.drosophila` directory.

            Args:
                overwrite (bool): Whether to overwrite existing files.
            """
            from python.drosophila import data

            data.download(overwrite, show_progress=True)

        @staticmethod
        def delete() -> None:
            """
            Delete all datasets saved in the local cache path.
            """
            from python.drosophila import data

            data.delete(verbose=True)


app = cli.build(drosophila)
