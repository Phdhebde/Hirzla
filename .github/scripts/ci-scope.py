#!/usr/bin/env python3
"""Decide which CI jobs a pull request needs, from the files it changes.

Usage: ci-scope.py BASE HEAD   (or ci-scope.py --all)

A changed file belongs to the workspace package whose directory holds it. A package is
affected when it changed or when it depends, directly or not, on a package that changed
(dependencies, dev-dependencies and build-dependencies alike, read from the manifests).
Each job runs when one of the packages it builds is affected or when one of its own paths
changed. The iOS job is the exception (HIR-69): it runs only when the iOS application itself
changed; what another crate breaks there shows on the push to dev, which runs every job.
A file that no rule knows runs everything: forgetting a job is worse than running one for
nothing.

Writes `name=true|false` lines and `packages=...` (cargo -p arguments, or --workspace) to
$GITHUB_OUTPUT, and a table to $GITHUB_STEP_SUMMARY. Standard library only.
"""

import os
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Files that change how everything builds or how this selection works: run every job.
GLOBAL = (
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "rustfmt.toml",
    "deny.toml",
    ".cargo/",
    ".github/workflows/ci.yml",
    ".github/actions/",
    ".github/scripts/ci-scope.py",
)

# Files no CI job builds or checks (`secrets` always runs). The workflow skips a pull request
# that changes only documentation; one that mixes it with code still lists it here.
NO_JOB = (
    "docs/",
    "website/",
    "brand/",
    "vitrine/",  # vitrine.yml builds and checks it
    "fuzz/",
    ".gitignore",
    ".gitattributes",
    "LICENSE",
    "NOTICE",
    ".DS_Store",
    ".github/workflows/",  # every other workflow runs on its own events
    ".github/scripts/",  # release scripts; the ones CI uses are listed in PATH_JOBS
    ".github/pull_request_template.md",
)

# Paths outside the Rust packages, and the jobs they need. Checked before NO_JOB.
PATH_JOBS = (
    (".github/scripts/install-tpm2-tss.sh", {"tpm"}),
    (".github/scripts/reproducible-build.sh", {"reproducible"}),
    (".github/scripts/sbom.py", {"reproducible"}),
    ("apps/desktop/package-lock.json", {"desktop_ui", "reproducible"}),
    ("apps/extension/package-lock.json", {"extension", "reproducible"}),
    ("apps/desktop/", {"desktop_ui"}),
    ("apps/extension/", {"extension"}),
    ("apps/ios/", {"ios"}),
    # Type check, catalogs and fonts of the Android interface run in the desktop_ui job.
    ("apps/mobile/ui/", {"desktop_ui", "android"}),
    ("apps/mobile/", {"android"}),
    ("sdk/go/", {"go"}),
)

# Paths outside a package that a package embeds or checks in its tests: a change there
# affects the package. The desktop application embeds its interface, and its test
# tests/ui_policy.rs also checks the Android one.
PATH_PACKAGES = (
    ("apps/desktop/ui/", "hirzla-desktop"),
    ("apps/mobile/ui/", "hirzla-desktop"),
)

# Jobs that build workspace packages: they run when one of these is affected.
PACKAGE_JOBS = {
    "tpm": {"hirzla-keystore"},
    "fido2": {"hirzla-keystore", "hirzla-core"},
    "android": {"hirzla-mobile-core", "hirzla-mobile", "hirzla-mobile-vaults"},
    "extension": {"hirzla-core", "hirzla-cli", "hirzla-native-host"},
    "reproducible": {
        "hirzla-core",
        "hirzla-cli",
        "hirzla-server",
        "hirzla-native-host",
        "hirzla-desktop",
    },
}

# Jobs that run only when one of these packages changed itself, not through a dependency.
DIRECT_JOBS = {
    "ios": {"hirzla-ios"},
}

JOBS = (
    "rust",
    "tpm",
    "fido2",
    "android",
    "ios",
    "desktop_ui",
    "extension",
    "reproducible",
    "deny",
    "go",
)

DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


def matches(path: str, rule: str) -> bool:
    return path == rule or (rule.endswith("/") and path.startswith(rule))


def workspace() -> dict[str, tuple[str, set[str]]]:
    """Package name -> (directory relative to the root, names of its path dependencies)."""
    members = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["members"]
    by_dir: dict[str, str] = {}
    manifests: dict[str, dict] = {}
    for member in members:
        manifest = tomllib.loads((ROOT / member / "Cargo.toml").read_text())
        by_dir[os.path.normpath(member)] = manifest["package"]["name"]
        manifests[member] = manifest

    packages: dict[str, tuple[str, set[str]]] = {}
    for member, manifest in manifests.items():
        tables = [manifest.get(t, {}) for t in DEPENDENCY_TABLES]
        for target in manifest.get("target", {}).values():
            tables += [target.get(t, {}) for t in DEPENDENCY_TABLES]
        deps = set()
        for table in tables:
            for spec in table.values():
                if isinstance(spec, dict) and "path" in spec:
                    dep_dir = os.path.normpath(os.path.join(member, spec["path"]))
                    if dep_dir in by_dir:
                        deps.add(by_dir[dep_dir])
        packages[by_dir[os.path.normpath(member)]] = (os.path.normpath(member), deps)
    return packages


def changed_files(base: str, head: str) -> list[str]:
    out = subprocess.run(
        ["git", "diff", "--name-only", f"{base}..{head}"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return [line for line in out.splitlines() if line]


def scope(files: list[str]) -> tuple[dict[str, bool], list[str], list[str]]:
    """Jobs to run, affected packages, and the files that forced every job (if any)."""
    packages = workspace()
    dirs = sorted(
        ((d, name) for name, (d, _) in packages.items()), key=lambda x: -len(x[0])
    )

    run = {job: False for job in JOBS}
    changed: set[str] = set()
    unknown: list[str] = []

    for path in files:
        if any(matches(path, rule) for rule in GLOBAL):
            return {job: True for job in JOBS}, sorted(packages), [path]
        owner = next((name for d, name in dirs if path.startswith(d + "/")), None)
        if owner:
            changed.add(owner)
            if path.endswith("/Cargo.toml"):
                run["deny"] = True
            continue
        changed.update(pkg for rule, pkg in PATH_PACKAGES if matches(path, rule))
        jobs = next((jobs for rule, jobs in PATH_JOBS if matches(path, rule)), None)
        if jobs is not None:
            for job in jobs:
                run[job] = True
            continue
        if path.endswith(".md") or any(matches(path, rule) for rule in NO_JOB):
            continue
        unknown.append(path)

    if unknown:
        return {job: True for job in JOBS}, sorted(packages), unknown

    dependents: dict[str, set[str]] = {name: set() for name in packages}
    for name, (_, deps) in packages.items():
        for dep in deps:
            dependents[dep].add(name)
    affected = set(changed)
    todo = list(changed)
    while todo:
        for dependent in dependents[todo.pop()]:
            if dependent not in affected:
                affected.add(dependent)
                todo.append(dependent)

    run["rust"] = bool(affected)
    for job, needs in PACKAGE_JOBS.items():
        if affected & needs:
            run[job] = True
    for job, needs in DIRECT_JOBS.items():
        if changed & needs:
            run[job] = True
    return run, sorted(affected), []


def main() -> int:
    if sys.argv[1:] == ["--all"]:
        run, affected, reason = (
            {job: True for job in JOBS},
            sorted(workspace()),
            ["full run"],
        )
        cargo = "--workspace"
    elif len(sys.argv) == 3:
        files = changed_files(sys.argv[1], sys.argv[2])
        run, affected, reason = scope(files)
        cargo = "--workspace" if reason else " ".join(f"-p {p}" for p in affected)
    else:
        print(__doc__, file=sys.stderr)
        return 2

    lines = [f"{job}={'true' if run[job] else 'false'}" for job in JOBS]
    lines.append(f"packages={cargo}")
    print("\n".join(lines))
    if reason:
        print(f"every job, because of: {' '.join(reason[:10])}", file=sys.stderr)
    if out := os.environ.get("GITHUB_OUTPUT"):
        with open(out, "a") as f:
            f.write("\n".join(lines) + "\n")
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a") as f:
            f.write("### CI scope\n\n")
            if reason:
                f.write(f"Every job runs, because of: `{'`, `'.join(reason[:10])}`\n\n")
            f.write("| Job | Runs |\n| --- | --- |\n")
            f.writelines(f"| {job} | {'yes' if run[job] else 'no'} |\n" for job in JOBS)
            f.write(f"\nAffected packages: {', '.join(affected) or 'none'}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
