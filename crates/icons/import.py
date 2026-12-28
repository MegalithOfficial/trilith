#!/usr/bin/env python3
"""Makes assets/ and src/names.rs from two npm packages.

    npm pack @phosphor-icons/core @primer/octicons
    mkdir phosphor octicons
    tar xzf phosphor-icons-core-*.tgz -C phosphor
    tar xzf primer-octicons-*.tgz -C octicons
    python3 import.py phosphor/package octicons/package
"""

import json
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).parent
WEIGHTS = ["thin", "light", "regular", "bold", "fill", "duotone"]

source, octicons = map(Path, sys.argv[1:3])


def absolute(shape):
    """Several paths become one, where a small m would count from the last."""
    number = r"[\s,]*(-?(?:\d+\.?\d*|\.\d+))"
    start = re.match(rf"\s*m{number}{number}[\s,]*", shape)
    if not start:
        assert shape.lstrip()[0] == "M", shape
        return shape
    rest = shape[start.end() :]
    return f"M{start[1]} {start[2]}" + ("" if rest[:1].isalpha() else "l") + rest


names = sorted(file.stem for file in (source / "assets/regular").glob("*.svg"))
# A licence for a drawing doesn't cover the trademark it shows.
names = [name for name in names if "-logo" not in name]

catalogue = (source / "dist/index.mjs").read_text()
tags = {
    name: [tag for tag in re.findall(r'"([^"]*)"', words) if not tag.startswith("*")]
    for name, words in re.findall(r'name: "([^"]+)".*?tags: \[(.*?)\]', catalogue, re.S)
}

for weight in WEIGHTS:
    lines = []
    for name in names:
        file = name if weight == "regular" else f"{name}-{weight}"
        svg = (source / "assets" / weight / f"{file}.svg").read_text()
        assert 'viewBox="0 0 256 256"' in svg and svg.count("<") == svg.count("<path") + 2, file
        paths = {"back": "", "front": ""}
        for path in re.findall(r"<path ([^>]*)/>", svg):
            place = "back" if 'opacity="0.2"' in path else "front"
            assert place == "back" or "opacity" not in path, file
            paths[place] += absolute(re.search(r'\bd="([^"]*)"', path)[1])
        assert "\t" not in svg and (paths["front"] or paths["back"]), file
        lines.append("\t".join([name, paths["front"], paths["back"]]).rstrip("\t"))
    (HERE / "assets" / f"{weight}.txt").write_text("\n".join(lines) + "\n")

# GitHub's own, for what only GitHub has. Its mark is there to point at GitHub;
# the other logos are left out.
drawn = {file.stem: file for file in (octicons / "build/svg").glob("*.svg")}
lines = []
for name, about in json.loads((octicons / "build/data.json").read_text()).items():
    if re.match("logo-|lockup-|copilot", name):
        continue
    if re.search("-fill(ed)?$", name) and re.sub("-fill(ed)?$", "", name) in {
        re.sub(r"-\d+$", "", file) for file in drawn
    }:
        continue
    # The small ones have thicker lines.
    fine = next((file for file in (f"{name}-24", f"{name}-16") if file in drawn), None)
    bold = next((file for file in (f"{name}-16", f"{name}-24") if file in drawn), None)
    if not fine:
        continue
    fill = next((f for f in (f"{name}-fill-24", f"{name}-fill-16") if f in drawn), fine)
    called = "github-mark" if name == "mark-github" else f"github-{name}"
    parts = [called]
    for file in (fine, bold, fill):
        svg = drawn[file].read_text()
        # Two are a little wider than high.
        side = str(max(map(int, re.search(r'viewBox="0 0 (\d+) (\d+)"', svg).groups())))
        assert svg.count("<") == svg.count("<path") + 2, file
        shapes = re.findall(r'<path[^>]*\bd="([^"]*)"', svg)
        parts += [side, "".join(absolute(shape) for shape in shapes)]
    lines.append("\t".join(parts))
    names.append(called)
    tags[called] = [word for word in about["keywords"] if word]
(HERE / "assets/github.txt").write_text("\n".join(sorted(lines)) + "\n")
shutil.copy(octicons / "LICENSE", HERE / "assets/LICENSE-octicons")
names.sort()

words = ("\t".join([name, " ".join(tags.get(name, []))]).rstrip("\t") for name in names)
(HERE / "assets/tags.txt").write_text("\n".join(words) + "\n")
shutil.copy(source / "LICENSE", HERE / "assets/LICENSE")

constants = "".join(
    f'    pub const {name.upper().replace("-", "_")}: Self = Self("{name}");\n' for name in names
)
listed = "".join(f'    "{name}",\n' for name in names)
(HERE / "src/names.rs").write_text(
    "// Made by import.py.\n\nuse super::Icon;\n\n"
    f"#[allow(missing_docs)]\nimpl Icon {{\n{constants}}}\n\n"
    f"/// In alphabetical order.\npub static NAMES: [&str; {len(names)}] = [\n{listed}];\n"
)
print(len(names), "icons")
