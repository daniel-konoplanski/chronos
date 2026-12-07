"""Checks that docs/spec/ and the `// spec:` tags in the tests agree, and prints coverage.

Usage: python tools/check_spec.py   (exit code 1 if anything is wrong)

The rules are described in docs/spec/README.md.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC_DIR = ROOT / "docs" / "spec"
SOURCE_DIRS = [ROOT / "core", ROOT / "app"]
SOURCE_SUFFIXES = {".rs", ".cs"}
SKIP_DIRS = {"target", "bin", "obj"}

ID = r"[A-Z]+-\d{3}"
HEADING = re.compile(rf"^### ({ID}): (.+)$")
ID_LIKE_HEADING = re.compile(r"^###\s+[A-Z]+-?\d")
VERIFIED = re.compile(r"^Verified by:\s*(.*)$")
TAG = re.compile(rf"//\s*spec:\s*({ID}(?:\s*,\s*{ID})*)\s*$")
TEST_FN = re.compile(r"^\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)|^\s*public\s+\w[\w<>]*\s+(\w+)\s*\(")


@dataclass
class Requirement:
    id: str
    title: str
    file: str
    line: int
    verified: str | None = None
    tests: list[str] = field(default_factory=list)

    @property
    def removed(self) -> bool:
        return self.title.startswith("(removed)")

    @property
    def kind(self) -> str | None:
        if self.verified is None:
            return None
        if self.verified == "test" or self.verified == "none":
            return self.verified
        if self.verified.startswith("manual:") and self.verified[len("manual:"):].strip():
            return "manual"
        return "invalid"


def read_spec(errors: list[str]) -> dict[str, Requirement]:
    reqs: dict[str, Requirement] = {}
    prefix_file: dict[str, str] = {}
    for path in sorted(SPEC_DIR.rglob("*.md")):
        if path.name == "README.md":
            continue
        rel = path.relative_to(ROOT).as_posix()
        current: Requirement | None = None
        for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            m = HEADING.match(line)
            if m:
                rid, title = m.groups()
                if rid in reqs:
                    other = reqs[rid]
                    errors.append(f"{rel}:{n}: duplicate ID {rid} (first in {other.file}:{other.line})")
                prefix = rid.split("-")[0]
                owner = prefix_file.setdefault(prefix, rel)
                if owner != rel:
                    errors.append(f"{rel}:{n}: prefix {prefix} is already used by {owner}")
                current = Requirement(rid, title.strip(), rel, n)
                reqs[rid] = current
                continue
            if ID_LIKE_HEADING.match(line):
                errors.append(f"{rel}:{n}: malformed requirement heading, expected '### ABC-001: Title': {line}")
                current = None
                continue
            if line.startswith("#"):
                current = None if line.startswith(("# ", "## ")) else current
                continue
            v = VERIFIED.match(line)
            if v and current is not None:
                if current.verified is not None:
                    errors.append(f"{rel}:{n}: second 'Verified by:' for {current.id}")
                current.verified = v.group(1).strip()
    for r in reqs.values():
        if r.removed:
            continue
        if r.kind is None:
            errors.append(f"{r.file}:{r.line}: {r.id} has no 'Verified by:' line")
        elif r.kind == "invalid":
            errors.append(f"{r.file}:{r.line}: {r.id}: 'Verified by: {r.verified}' must be 'test', 'none' or 'manual: <how>'")
    return reqs


def source_files() -> list[Path]:
    files = []
    for base in SOURCE_DIRS:
        for path in base.rglob("*"):
            if path.suffix in SOURCE_SUFFIXES and not SKIP_DIRS.intersection(path.relative_to(base).parts):
                files.append(path)
    return sorted(files)


def read_tags(reqs: dict[str, Requirement], errors: list[str]) -> None:
    for path in source_files():
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, line in enumerate(lines):
            m = TAG.search(line)
            if not m:
                continue
            test = next_function(lines, i + 1)
            where = f"{rel}:{i + 1}"
            if test is None:
                errors.append(f"{where}: spec tag is not followed by a test function")
                continue
            for rid in (s.strip() for s in m.group(1).split(",")):
                r = reqs.get(rid)
                if r is None:
                    errors.append(f"{where}: {test} is tagged with unknown ID {rid}")
                elif r.removed:
                    errors.append(f"{where}: {test} is tagged with removed requirement {rid}")
                elif r.kind != "test":
                    errors.append(f"{where}: {test} covers {rid}, but {rid} says 'Verified by: {r.verified}'; change it to 'test' or remove the tag")
                else:
                    r.tests.append(f"{rel} {test}")


def next_function(lines: list[str], start: int) -> str | None:
    """Returns the name of the function right after a tag, skipping attributes and comments."""
    for line in lines[start:start + 6]:
        stripped = line.strip()
        if not stripped or stripped.startswith(("#[", "[", "//", "///")):
            continue
        m = TEST_FN.match(line)
        return (m.group(1) or m.group(2)) if m else None
    return None


def main() -> int:
    errors: list[str] = []
    reqs = read_spec(errors)
    read_tags(reqs, errors)

    for r in reqs.values():
        if r.kind == "test" and not r.tests and not r.removed:
            errors.append(f"{r.file}:{r.line}: {r.id} says 'Verified by: test' but no test is tagged with it")

    counts = {"test": 0, "manual": 0, "none": 0}
    group = None
    for r in sorted(reqs.values(), key=lambda r: (r.file, r.id)):
        if r.removed:
            continue
        folder = Path(r.file).parent.relative_to(SPEC_DIR.relative_to(ROOT)).as_posix()
        if folder != group:
            group = folder
            print(f"\n[{folder}]")
        kind = r.kind if r.kind in counts else "invalid"
        counts[kind] = counts.get(kind, 0) + 1
        print(f"{r.id:<10} {kind:<7} {r.title}")
        for t in r.tests:
            print(f"{'':<18}{t}")

    active = sum(1 for r in reqs.values() if not r.removed)
    print(
        f"\n{active} requirements: {counts['test']} tested, {counts['manual']} manual, "
        f"{counts['none']} not verified yet"
    )
    if errors:
        print(f"\n{len(errors)} problem(s):", file=sys.stderr)
        for e in errors:
            print(f"  {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
