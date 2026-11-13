from importlib import metadata

from cyclopts import App


def build(cls: type, version: bool = True) -> App:
    """
    Build a CLI by recursively traversing a class structure,
    staticmethods become commands.

    Args:
        cls (type): The class with the CLI layout.
        version (bool): Whether to include a `--version` flag, where version
            detected from package metadata if matches class name.

    Returns:
        App: The cyclopts app.
    """
    default_command = None
    version_arg = None
    for key, value in cls.__dict__.items():
        if isinstance(value, staticmethod) and key == "default":
            default_command = value
            break
    if version:
        version_arg = metadata.version(cls.__name__)
    app = App(
        name=cls.__name__,
        help=cls.__doc__,
        help_on_error=True,
        default_command=default_command,
        version=version_arg,
    )
    for key, value in cls.__dict__.items():
        if isinstance(value, type):
            subcommand = build(value, version=False)
            app.command(subcommand)
        elif isinstance(value, staticmethod) and key != "default":
            app.command(value)
    return app
