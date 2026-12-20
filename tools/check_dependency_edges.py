#!/usr/bin/env python3
"""Validate the M0 workspace's internal Cargo dependency allowlist."""

import json
import subprocess
import sys


ALLOWED_INTERNAL_DEPENDENCIES = {
    "gaf-core": set(),
    "gaf-di": {"gaf-core"},
    "gaf-diagnostics": {"gaf-core"},
    "gaf-graphics": {"gaf-core"},
    "gaf-m0-render": set(),
    "gaf-macros": set(),
    "gaf-platform": {"gaf-core"},
    "gaf-reactive": {"gaf-core"},
    "gaf-runtime": {"gaf-core", "gaf-di", "gaf-diagnostics"},
}


def main() -> int:
    result = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode:
        sys.stderr.write(result.stderr)
        return result.returncode

    metadata = json.loads(result.stdout)
    workspace_ids = set(metadata["workspace_members"])
    packages = [package for package in metadata["packages"] if package["id"] in workspace_ids]
    package_names = {package["name"] for package in packages}
    errors = []
    graph = {}

    for package in packages:
        name = package["name"]
        allowed = ALLOWED_INTERNAL_DEPENDENCIES.get(name)
        if allowed is None:
            errors.append(f"{name}: add this workspace package to the dependency allowlist")
            continue

        internal = {
            dependency["name"]
            for dependency in package["dependencies"]
            if dependency["name"] in package_names
        }
        forbidden = internal - allowed
        missing = allowed - internal
        if forbidden:
            errors.append(f"{name}: forbidden internal dependencies: {sorted(forbidden)}")
        if missing:
            errors.append(f"{name}: allowlisted packages are not workspace members: {sorted(missing)}")
        graph[name] = internal

    visiting = set()
    visited = set()

    def visit(name: str) -> None:
        if name in visiting:
            errors.append(f"internal dependency cycle includes {name}")
            return
        if name in visited:
            return
        visiting.add(name)
        for dependency in graph.get(name, set()):
            visit(dependency)
        visiting.remove(name)
        visited.add(name)

    for package in graph:
        visit(package)

    if errors:
        sys.stderr.write("\n".join(errors) + "\n")
        return 1
    print("Internal dependency edges match the allowlist; the graph is acyclic.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
