#!/usr/bin/env python3
"""Prints the licences of all crates that end up in the program and its widgets."""

import json
import subprocess
import sys
from collections import defaultdict
from pathlib import Path


def used(target):
    """The crates built for a target, without those only tests or builds need."""
    command = ["cargo", "metadata", "--locked", "--format-version=1", "--filter-platform", target]
    data = json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout)
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    todo, seen = list(data["workspace_members"]), set()
    while todo:
        crate = todo.pop()
        if crate not in seen:
            seen.add(crate)
            for dependency in nodes[crate]["deps"]:
                if any(kind["kind"] is None for kind in dependency["dep_kinds"]):
                    todo.append(dependency["pkg"])
    return {crate["id"]: crate for crate in data["packages"] if crate["id"] in seen and crate["source"]}


host = subprocess.run(["rustc", "-vV"], check=True, stdout=subprocess.PIPE, text=True).stdout
host = host.split("host: ")[1].split()[0]
crates = used(host) | used("wasm32-wasip3")

texts, without = defaultdict(set), []
for crate in crates.values():
    name = f"{crate['name']} {crate['version']}"
    folder = Path(crate["manifest_path"]).parent
    files = [
        file
        for file in folder.iterdir()
        if file.is_file() and file.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE"))
    ]
    for file in files:
        texts[file.read_text(errors="replace").strip()].add(name)
    if not files:
        without.append(f"{name}: {crate['license']} ({crate['repository']})")

print("Trilith contains the following crates.\n")
for text, names in sorted(texts.items(), key=lambda entry: sorted(entry[1])):
    print("=" * 80, *sorted(names), "-" * 80, text, "", sep="\n")
if without:
    print("=" * 80, "Only the names of their licences come with these:", *sorted(without), sep="\n")
print(len(crates), "crates,", len(without), "without a licence file", file=sys.stderr)
