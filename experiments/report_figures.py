"""Reproduce the figures of the report from the raw results of P11 (P12.1). Standard library only.

    python3 experiments/report_figures.py          write docs/research/figures
    python3 experiments/report_figures.py --check  fail unless the written figures are reproduced byte for byte

Each figure is an SVG with a CSV of the plotted values. manifest.json records the SHA-256 of every source and output.
The check fails when a source is missing or differs from the manifest, when the raw data lack a cell, or when a
regenerated file differs from the one on disk.
"""
import csv
import hashlib
import io
import json
import math
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIGURES = Path("docs/research/figures")
SOURCES = {
    "scaling": Path("docs/validation/p11-2-scaling-matrix.jsonl"),
    "ablation": Path("docs/validation/p11-3-ablation-matrix.jsonl"),
    "uncertainty": Path("docs/validation/p11-5-uncertainty.jsonl"),
}
GRIDS = ["union", "linear", "geometric", "sampled-splitters", "prefix"]
ABLATION_ROWS = GRIDS + ["ralps", "std"]
DRIFT_SORTERS = ["std", "sequential", "parallel-1", "parallel-2", "parallel-4", "parallel-8", "parallel-12"]
DRIFT_SIZE = 1_000_000

# Reference palette of the dataviz method, light mode; text never wears a series color.
TEXT = "#191919"
TEXT_SECONDARY = "#666666"
GRID = "#e3e3e3"
SERIES = ["#257de0", "#f47230"]
# Slot 1 mixed with 80 % white: a band behind the line of slot 1, opaque so that every renderer draws it alike.
BAND = "#d3e5f9"
FONT = "font-family=\"-apple-system,Segoe UI,Helvetica,Arial,sans-serif\""


class FigureError(Exception):
    """The raw data cannot give a figure."""


def read_jsonl(path):
    records = []
    for number, line in enumerate(path.read_text().splitlines(), 1):
        try:
            records.append(json.loads(line))
        except json.JSONDecodeError as error:
            raise FigureError(f"{path}:{number}: not JSON ({error.msg})") from None
    return records


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def number(value):
    """A value of a CSV or SVG, with the same text on every machine."""
    return f"{value:.4f}"


# Data of the figures.

def scaling_rows(records):
    """Per size: median, smallest and largest speedup of parallel-12 over std across the inputs."""
    medians = {}
    for record in records:
        if "elapsed_ns" in record:
            key = (record["manifest"]["count"], record["input"], record["sorter"])
            medians[key] = statistics.median(record["elapsed_ns"])
    rows = []
    for size in sorted({size for size, _, _ in medians}):
        inputs = sorted({name for count, name, _ in medians if count == size})
        speedups = []
        for name in inputs:
            missing = [sorter for sorter in ("std", "parallel-12") if (size, name, sorter) not in medians]
            if missing:
                raise FigureError(f"scaling: {name} at {size} keys has no {missing[0]}")
            speedups.append(medians[(size, name, "std")] / medians[(size, name, "parallel-12")])
        rows.append({"keys": size, "inputs": len(inputs), "median": statistics.median(speedups),
                     "lowest": min(speedups), "highest": max(speedups)})
    if not rows:
        raise FigureError("scaling: no timing")
    return rows


def ablation_rows(records):
    """Per sorter: time over the fastest of the five grids of the same input, median and range across inputs."""
    medians = {}
    for record in records:
        if "elapsed_ns" in record:
            medians[(record["key"], record["input"], record["sorter"])] = statistics.median(record["elapsed_ns"])
    inputs = sorted({(key, name) for key, name, _ in medians})
    if not inputs:
        raise FigureError("ablation: no timing")
    ratios = {sorter: [] for sorter in ABLATION_ROWS}
    for key, name in inputs:
        for sorter in ABLATION_ROWS:
            if (key, name, sorter) not in medians:
                raise FigureError(f"ablation: {key} {name} has no {sorter}")
        fastest = min(medians[(key, name, grid)] for grid in GRIDS)
        for sorter in ABLATION_ROWS:
            ratios[sorter].append(medians[(key, name, sorter)] / fastest)
    return [{"sorter": sorter, "inputs": len(inputs), "median": statistics.median(values),
             "lowest": min(values), "highest": max(values), "fastest_on": sum(value == 1.0 for value in values)}
            for sorter, values in ratios.items()]


def uncertainty_rows(records):
    """The speedup of parallel-12 over std with its interval, per key type and input."""
    rows = [{"dtype": record["dtype"], "input": record["input"], "speedup": record["speedup"],
             "low": record["speedup_low"], "high": record["speedup_high"], "verdict": record["verdict"]}
            for record in records if record.get("sorter") == "parallel-12"]
    if not rows:
        raise FigureError("uncertainty: no parallel-12 cell")
    return rows


def drift_rows(scaling, uncertainty):
    """Median of the scaling matrix over the median of the raw timings, per u64 cell of 1,000,000 keys."""
    earlier = {(record["input"], record["sorter"]): statistics.median(record["elapsed_ns"])
               for record in scaling
               if "elapsed_ns" in record and record["manifest"]["count"] == DRIFT_SIZE
               and record["manifest"]["dtype"] == "u64"}
    rows = []
    for record in uncertainty[1:]:
        key = (record["input"], record["sorter"])
        if record["dtype"] != "u64" or record["sorter"] not in DRIFT_SORTERS:
            continue
        if key not in earlier:
            raise FigureError(f"drift: the scaling matrix has no {key[0]} {key[1]} at {DRIFT_SIZE} keys")
        before = earlier[key]
        rows.append({"sorter": record["sorter"], "input": record["input"], "ratio": before / record["median_ns"],
                     "inside": record["median_low_ns"] <= before <= record["median_high_ns"]})
    if not rows:
        raise FigureError("drift: no common cell")
    later = {(row["input"], row["sorter"]) for row in rows}
    missing = sorted(key for key in earlier if key[1] in DRIFT_SORTERS and key not in later)
    if missing:
        raise FigureError(f"drift: the raw timings have no u64 {missing[0][0]} {missing[0][1]} at {DRIFT_SIZE} keys")
    return rows


# Drawing.

class Svg:
    def __init__(self, width, height, title, description):
        self.width, self.height = width, height
        self.parts = [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
            f'viewBox="0 0 {width} {height}" role="img" {FONT}>',
            f"<title>{escape(title)}</title><desc>{escape(description)}</desc>",
            f'<rect width="{width}" height="{height}" fill="#ffffff"/>',
            f'<text x="16" y="26" font-size="15" font-weight="600" fill="{TEXT}">{escape(title)}</text>',
        ]

    def text(self, x, y, content, size=12, anchor="start", color=TEXT_SECONDARY):
        self.parts.append(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" text-anchor="{anchor}" '
                          f'fill="{color}">{escape(content)}</text>')

    def line(self, x1, y1, x2, y2, color=GRID, width=1, dash=None):
        dashes = f' stroke-dasharray="{dash}"' if dash else ""
        self.parts.append(f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="{color}" '
                          f'stroke-width="{width}" stroke-linecap="round"{dashes}/>')

    def dot(self, x, y, color, filled=True, radius=4):
        fill = color if filled else "#ffffff"
        self.parts.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{radius}" fill="{fill}" stroke="{color}" '
                          f'stroke-width="2"/>')

    def raw(self, part):
        self.parts.append(part)

    def bytes(self):
        return ("\n".join(self.parts) + "\n</svg>\n").encode()


def escape(text):
    return str(text).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")


class LogAxis:
    """A horizontal or vertical logarithmic scale from `low` to `high` mapped onto `start` to `end`."""

    def __init__(self, low, high, start, end):
        self.low, self.high = math.log10(low), math.log10(high)
        self.start, self.end = start, end

    def __call__(self, value):
        return self.start + (math.log10(value) - self.low) / (self.high - self.low) * (self.end - self.start)


def ratio_ticks(low, high):
    candidates = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10]
    return [tick for tick in candidates if low <= tick <= high]


def tick_label(value):
    return f"{value:g}×"


def vertical_ratio_grid(svg, axis, top, bottom, ticks):
    for tick in ticks:
        x = axis(tick)
        svg.line(x, top, x, bottom, color=TEXT_SECONDARY if tick == 1 else GRID, dash="4 3" if tick == 1 else None)
        svg.text(x, bottom + 16, tick_label(tick), anchor="middle")


def scaling_figure(rows):
    svg = Svg(720, 380, "Speedup of the parallel recursion (12 workers) over std, by input size",
              "Median and range across the 13 inputs of the scaling matrix, u64 keys; above 1 is faster than std.")
    left, right, top, bottom = 70, 640, 60, 320
    x_axis = LogAxis(rows[0]["keys"] / 2, rows[-1]["keys"] * 2, left, right)
    low = min(row["lowest"] for row in rows) / 1.3
    high = max(row["highest"] for row in rows) * 1.3
    y_axis = LogAxis(low, high, bottom, top)
    band_top = " ".join(f"{x_axis(row['keys']):.1f},{y_axis(row['highest']):.1f}" for row in rows)
    band_bottom = " ".join(f"{x_axis(row['keys']):.1f},{y_axis(row['lowest']):.1f}" for row in reversed(rows))
    svg.raw(f'<polygon points="{band_top} {band_bottom}" fill="{BAND}"/>')
    for tick in ratio_ticks(low, high):
        y = y_axis(tick)
        svg.line(left, y, right, y, color=TEXT_SECONDARY if tick == 1 else GRID, dash="4 3" if tick == 1 else None)
        svg.text(left - 8, y + 4, tick_label(tick), anchor="end")
    for row in rows:
        x = x_axis(row["keys"])
        svg.text(x, bottom + 18, f"{row['keys']:,}", anchor="middle")
    svg.text((left + right) / 2, bottom + 40, "keys (logarithmic)", anchor="middle")
    points = " ".join(f"{x_axis(row['keys']):.1f},{y_axis(row['median']):.1f}" for row in rows)
    svg.raw(f'<polyline points="{points}" fill="none" stroke="{SERIES[0]}" stroke-width="2" '
            f'stroke-linejoin="round"/>')
    for row in rows:
        svg.dot(x_axis(row["keys"]), y_axis(row["median"]), SERIES[0])
    last = rows[-1]
    svg.text(x_axis(last["keys"]) + 10, y_axis(last["median"]) + 4, f"median {last['median']:.2f}×", color=TEXT)
    svg.text(x_axis(last["keys"]) + 10, y_axis(last["highest"]) + 4, f"best {last['highest']:.2f}×")
    svg.text(x_axis(last["keys"]) + 10, y_axis(last["lowest"]) + 4, f"worst {last['lowest']:.2f}×")
    svg.text(left, 46, "Line: median over inputs. Band: slowest to fastest input. Dashed: as fast as std.")
    return svg.bytes()


def uncertainty_figure(rows):
    inputs = sorted({row["input"] for row in rows},
                    key=lambda name: -max(row["speedup"] for row in rows if row["input"] == name))
    row_height = 24
    top, left, right = 76, 120, 680
    bottom = top + row_height * len(inputs)
    svg = Svg(720, bottom + 50, "Speedup of 12 workers over std with 95 % intervals, 1,000,000 keys",
              "Percentile bootstrap intervals of the ratio of medians from the raw timings of P11.4; "
              "an interval that crosses 1 is undecided.")
    low = min(row["low"] for row in rows) / 1.2
    high = max(row["high"] for row in rows) * 1.2
    axis = LogAxis(low, high, left, right)
    vertical_ratio_grid(svg, axis, top - 8, bottom, ratio_ticks(low, high))
    for index, (dtype, color) in enumerate(zip(("u64", "f64"), SERIES)):
        svg.dot(left + index * 70, 50, color)
        svg.text(left + index * 70 + 10, 54, dtype, color=TEXT)
    svg.text(left + 150, 54, "Dot: speedup. Line: 95 % interval. Dashed: as fast as std.")
    for position, name in enumerate(inputs):
        y = top + position * row_height + row_height / 2
        svg.text(left - 10, y + 4, name, anchor="end", color=TEXT)
        for offset, (dtype, color) in zip((-5, 5), zip(("u64", "f64"), SERIES)):
            row = next(row for row in rows if row["input"] == name and row["dtype"] == dtype)
            svg.line(axis(row["low"]), y + offset, axis(row["high"]), y + offset, color=color, width=2)
            svg.dot(axis(row["speedup"]), y + offset, color)
    return svg.bytes()


def ablation_figure(rows):
    row_height = 30
    top, left, right = 70, 150, 560
    bottom = top + row_height * len(rows)
    svg = Svg(760, bottom + 50, "Time of each variant over the fastest grid of the same input",
              "Median and range across 26 inputs of 1,000,000 u64 and f64 keys, one thread; 1 is the fastest grid.")
    low = min(0.9, min(row["lowest"] for row in rows) / 1.1)
    high = max(row["highest"] for row in rows) * 1.15
    axis = LogAxis(low, high, left, right)
    ticks = [tick for tick in (0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 3, 5, 10) if low <= tick <= high]
    for tick in ticks:
        x = axis(tick)
        svg.line(x, top - 8, x, bottom, color=GRID)
        svg.text(x, bottom + 16, tick_label(tick), anchor="middle")
    svg.text(16, 50, "Dot: median over inputs. Line: best to worst input. Right: the median, and the inputs where "
             "the grid was fastest.")
    for position, row in enumerate(rows):
        y = top + position * row_height + row_height / 2
        svg.text(left - 10, y + 4, row["sorter"], anchor="end", color=TEXT)
        svg.line(axis(row["lowest"]), y, axis(row["highest"]), y, color=SERIES[0], width=2)
        svg.dot(axis(row["median"]), y, SERIES[0])
        label = f"{row['median']:.2f}×"
        if row["sorter"] in GRIDS:
            label += f", fastest on {row['fastest_on']}"
        svg.text(right + 16, y + 4, label)
    return svg.bytes()


def drift_figure(rows):
    row_height = 28
    top, left, right = 76, 120, 680
    bottom = top + row_height * len(DRIFT_SORTERS)
    svg = Svg(720, bottom + 50, "Median of the scaling matrix over the median of the raw timings, a day later",
              "u64 keys, 1,000,000 keys, 13 inputs per sorter; a hollow dot lies outside the 95 % interval of "
              "the later run.")
    low = min(row["ratio"] for row in rows) / 1.1
    high = max(row["ratio"] for row in rows) * 1.1
    axis = LogAxis(min(low, 0.9), max(high, 1.1), left, right)
    ticks = [tick for tick in (0.7, 0.8, 0.9, 1, 1.1, 1.2, 1.3) if min(low, 0.9) <= tick <= max(high, 1.1)]
    vertical_ratio_grid(svg, axis, top - 8, bottom, ticks)
    svg.dot(left, 50, SERIES[0])
    svg.text(left + 10, 54, "inside the interval", color=TEXT)
    svg.dot(left + 140, 50, SERIES[0], filled=False)
    svg.text(left + 150, 54, "outside", color=TEXT)
    inside = sum(row["inside"] for row in rows)
    svg.text(left + 220, 54, f"{inside} of {len(rows)} inside. Below 1: the earlier run was faster.")
    for position, sorter in enumerate(DRIFT_SORTERS):
        y = top + position * row_height + row_height / 2
        svg.text(left - 10, y + 4, sorter, anchor="end", color=TEXT)
        for row in sorted((row for row in rows if row["sorter"] == sorter), key=lambda row: row["ratio"]):
            svg.dot(axis(row["ratio"]), y, SERIES[0], filled=row["inside"])
    return svg.bytes()


def table(rows):
    out = io.StringIO()
    writer = csv.DictWriter(out, fieldnames=list(rows[0]), lineterminator="\n")
    writer.writeheader()
    for row in rows:
        writer.writerow({key: number(value) if isinstance(value, float) else value for key, value in row.items()})
    return out.getvalue().encode()


def generate(root=ROOT):
    """The bytes of every output file, by name, and the SHA-256 of every source, by path."""
    data = {}
    sources = {}
    for name, path in SOURCES.items():
        full = root / path
        if not full.is_file():
            raise FigureError(f"missing source {path}")
        sources[str(path)] = sha256(full.read_bytes())
        data[name] = read_jsonl(full)
    figures = {
        "scaling-speedup": (scaling_rows(data["scaling"]), scaling_figure),
        "uncertainty-parallel-12": (uncertainty_rows(data["uncertainty"]), uncertainty_figure),
        "ablation-grids": (ablation_rows(data["ablation"]), ablation_figure),
        "run-drift": (drift_rows(data["scaling"], data["uncertainty"]), drift_figure),
    }
    outputs = {}
    for name, (rows, draw) in figures.items():
        outputs[f"{name}.svg"] = draw(rows)
        outputs[f"{name}.csv"] = table(rows)
    manifest = {"generator": "experiments/report_figures.py", "sources": sources,
                "outputs": {name: sha256(content) for name, content in sorted(outputs.items())}}
    outputs["manifest.json"] = (json.dumps(manifest, indent=1, sort_keys=True) + "\n").encode()
    return outputs


def check(root=ROOT):
    """The problems of the figures on disk: a source that changed, a file that differs or is missing."""
    directory = root / FIGURES
    problems = []
    manifest_path = directory / "manifest.json"
    if not manifest_path.is_file():
        return [f"missing {FIGURES / 'manifest.json'}"]
    recorded = json.loads(manifest_path.read_text())
    for path, digest in recorded.get("sources", {}).items():
        full = root / path
        if not full.is_file():
            problems.append(f"missing source {path}")
        elif sha256(full.read_bytes()) != digest:
            problems.append(f"source {path} differs from the manifest")
    if problems:
        return problems
    try:
        outputs = generate(root)
    except FigureError as error:
        return [str(error)]
    for name, content in sorted(outputs.items()):
        path = directory / name
        if not path.is_file():
            problems.append(f"missing {FIGURES / name}")
        elif path.read_bytes() != content:
            problems.append(f"{FIGURES / name} is not reproduced")
    extra = sorted(path.name for path in directory.iterdir() if path.name not in outputs)
    problems.extend(f"unexpected {FIGURES / name}" for name in extra)
    return problems


def main(arguments):
    if arguments == ["--check"]:
        problems = check()
        for problem in problems:
            print(f"problem: {problem}")
        print(f"{len(problems)} problems")
        return 1 if problems else 0
    if arguments:
        print(__doc__)
        return 2
    try:
        outputs = generate()
    except FigureError as error:
        print(f"report_figures: {error}", file=sys.stderr)
        return 1
    directory = ROOT / FIGURES
    directory.mkdir(parents=True, exist_ok=True)
    for name, content in outputs.items():
        (directory / name).write_bytes(content)
    print(f"{len(outputs)} files written to {FIGURES}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
