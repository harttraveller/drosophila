## Type annotations

Always use type annotations. Do not use `# type: ignore` or modify the ruff or pyright configs to mitigate type errors. Avoid using `typing.Any` either explicitly or implicitly unless it is absolutely necessary. If you use it, always ask yourself whether it could've been reasonably avoided, and if so, add an explicit type.

## Literal types

If you would use a `typing.Literal` type more than once, then define it as a literal type and reuse that literal type.

Don't do:

```python
from typing import Literal

def fn1() -> Literal["A", "B", "C"]:
    ...

def fn2() -> Literal["A", "B", "C"]:
    ...
```

Do do:

```python
from typing import Literal

type Letter = Literal["A", "B", "C"]

def fn1() -> Letter:
    ...

def fn2() -> Letter:
    ...
```

Preferably these are defined in a common module. Check to see if one exists before creating it.

## Linting

Run `uv run ruff check --fix` after every change. Fix all warnings that are not automatically fixed/fixable.

## Type checking

After changing any Python file, run pyright on it and fix every error and warning before reporting the change as done:

```sh
uv run pyright path/to/file.py
```

Type errors are not acceptable.

## Property idempotence

Reading a property must not change observable state. A property may fill a cache, but it must not create, delete or modify model elements. If a value has to be created on first use, do it in a method whose name says so, or at the point of mutation.