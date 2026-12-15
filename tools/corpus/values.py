"""Operations on values, judged by the standard's reference calculator.

A build tool, never product code. Draws numbers, units, and times from a
fixed seed, lets the reference calculator do each operation, and writes what
it gives, so that the evaluator's values are held against it.

    python3 tools/corpus/values.py <file>

One case a line, its parts apart by tabs: the operation, what it takes, and
the outcome. A number is a decimal, or `numerator/denominator` where its
decimals do not end, with a space and its unit if it has one; a time is ISO 8601; a range is its two times with ` .. `
between. The outcome is a value, `empty`, or `! ` and the kind of reason; a
list is joined by ` ; `. A case the calculator does not define is left out.
"""

from __future__ import annotations

import datetime as dt
import random
import re
import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "standard" / "reference"))

from calculator import operations as O  # noqa: E402
from calculator import values as V  # noqa: E402

ZONE = dt.timezone(dt.timedelta(hours=7))
EDGE = [0, 1, -1, 2, 10, 2**31, 2**62, 2**63 - 1, -(2**63), 2**63, 2**64, 10**30, -(10**30)]
UNITS = ["IDR", "USD", "second", "minute", "hour", "day", "week", "month", "year",
         "g", "kg", "mm", "cm", "m", "km"]
LENGTHS = ["second", "minute", "hour", "day", "week", "month", "year"]


class Draw(random.Random):
    def whole(self) -> int:
        return self.choice([lambda: self.choice(EDGE) + self.randint(-2, 2),
                            lambda: self.randint(-1000, 1000),
                            lambda: self.randint(-(10**12), 10**12),
                            lambda: self.randint(-(2**64), 2**64)])()

    def fraction(self) -> Fraction:
        below = self.choice([1, 1, 2, 4, 5, 8, 10, 100, 3, 7, 360, abs(self.whole()) or 1])
        return Fraction(self.whole(), below)

    def unit(self) -> V.Unit:
        kind = self.random()
        if kind < 0.3:
            return V.DIMENSIONLESS
        powers = {self.choice(UNITS): self.choice([1, 1, 1, 1, 2, 3])}
        if kind > 0.6:
            powers[self.choice(UNITS)] = self.choice([1, -1, -1, -2, -3])
        return V.Unit.from_map(powers)

    def number(self) -> V.Number:
        return V.Number(self.fraction(), self.unit())

    def pair(self) -> tuple[V.Number, V.Number]:
        """Two numbers, more often than not of one unit."""
        a, b = self.number(), self.number()
        return (a, V.Number(b.value, a.unit)) if self.random() < 0.7 else (a, b)

    def date(self) -> dt.date:
        day = self.choice([1, 15, 28, 29, 30, 31])
        year, month = self.randint(1900, 2100), self.randint(1, 12)
        while True:
            try:
                return dt.date(year, month, day)
            except ValueError:
                day -= 1

    def time(self) -> dt.date:
        if self.random() < 0.6:
            return self.date()
        zone = dt.timezone(dt.timedelta(minutes=self.choice([0, 420, 540, 330, -300, -210])))
        at = dt.time(self.randint(0, 23), self.randint(0, 59), self.choice([0, 0, 59]))
        return dt.datetime.combine(self.date(), at, zone)

    def length(self) -> V.Number:
        value = self.choice([self.randint(-40, 40), Fraction(self.randint(-40, 40), 2)])
        return V.Number(Fraction(value), V.parse_unit(self.choice(LENGTHS)))

    def step(self) -> V.Number:
        """Never so short that a range falls into thousands of pieces."""
        value = Fraction(self.randint(0, 40), self.choice([1, 1, 2]))
        unit = self.choice(LENGTHS[3:])
        return V.Number(value, V.parse_unit(unit)) if self.random() < 0.8 else \
            V.Number(value * 12, V.parse_unit("hour"))

    def range(self) -> V.Range:
        a = self.date()
        b = a + dt.timedelta(days=self.randint(0, 120))
        if self.random() < 0.4:
            at = dt.time(self.randint(0, 23), tzinfo=ZONE)
            a, b = dt.datetime.combine(a, at), dt.datetime.combine(b, dt.time(23, tzinfo=ZONE))
        return V.Range(a, b)


def write(x: object) -> str:
    if x is V.EMPTY:
        return "empty"
    if isinstance(x, bool):
        return "yes" if x else "no"
    if isinstance(x, V.Number):
        text = V.format_numeral(x.value).replace(",", "").replace("−", "-")
        return text if x.unit.dimensionless else f"{text} {x.unit}"
    if isinstance(x, V.Unit):
        return str(x)
    if isinstance(x, V.Range):
        return f"{write(x.start)} .. {write(x.end)}"
    if isinstance(x, V.Collection):
        return " ; ".join(write(m) for m in x.members)
    if isinstance(x, dt.datetime) and x.microsecond:
        return re.sub(r"(\.\d*[1-9])0+", r"\1", x.isoformat())
    if isinstance(x, dt.date):
        return x.isoformat()
    raise TypeError(x)


def cases(draw: Draw):
    """The operation, how it is done, and what it takes."""
    for _ in range(4000):
        a, b = draw.pair()
        yield "add", lambda a, b: O.add(a, b, ZONE), (a, b)
        yield "sub", lambda a, b: O.subtract(a, b, ZONE), (a, b)
        yield "mul", O.multiply, (a, b)
        yield "div", O.divide, (a, b)
        yield "less", lambda a, b: O.compare("<", a, b, ZONE), (a, b)
        yield "equal", lambda a, b: O.equals(a, b, ZONE), (a, b)
        yield "floor_multiple", O.floor_multiple, (a, b)
        yield "power", O.power, (a, V.Number(Fraction(draw.randint(-4, 4))))
        yield "convert", O.convert, (a, draw.choice([b.unit, draw.unit()]))
    for _ in range(4000):
        a, b, n = draw.time(), draw.time(), draw.length()
        unit = V.parse_unit(draw.choice(LENGTHS))
        yield "shift", lambda t, n: O.shift(t, n, 1), (a, n)
        yield "difference", lambda a, b, u: O.difference(a, b, u, ZONE), (a, b, unit)
        yield "range", lambda a, b: O.make_range(a, b, ZONE), (a, b)
        yield "before", lambda a, b: O.compare("<", a, b, ZONE), (a, b)
        r, s = draw.range(), draw.range()
        near = draw.choice([r.start, r.end, s.start])
        s = draw.choice([s, V.Range(near, max(near, r.end) if type(near) is type(r.end) else near)])
        yield "overlap", lambda r, s: O.overlap(r, s, ZONE), (r, s)
        yield "in", lambda t, r: O.within(t, r, ZONE), (draw.choice([a, r.start, r.end]), r)
        yield "span", lambda r, u: O.span(r, u, ZONE), (r, unit)
        yield "split", lambda r, n: O.split(r, n, ZONE), (r, draw.step())


def main() -> int:
    lines = []
    for name, operation, takes in cases(Draw(20261215)):
        try:
            outcome = write(operation(*takes))
        except V.NotComputable as why:
            outcome = f"! {why.kind}"
        except (V.NotationError, V.NotDefined, OverflowError):
            continue
        lines.append("\t".join([name, *map(write, takes), outcome]))
    Path(sys.argv[1]).write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"values: {len(lines)} operations in {sys.argv[1]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
