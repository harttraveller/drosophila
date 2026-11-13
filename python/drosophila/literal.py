"""Literal types used in more than one place. Define a literal here once and import it."""

from typing import Literal

type Side = Literal["left", "right"]
"""A body side, as the fly sees it."""

type Aggregate = Literal["last", "mean"]
"""How samples pushed between two ticks are combined: keep the newest, or average them."""
