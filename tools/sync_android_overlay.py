#!/usr/bin/env python3
"""Export modified/new glassui source files into android-overlay/ and refresh the GlassUI git patch."""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ANDROID_SOURCE = ROOT / 'glassui'
OVERLAY = ROOT / 'android-overlay'
PATCH = OVERLAY / 'glassui-modifications.patch'
BASE_COMMIT = '07186eb17090a5a4f8e49c4819cf0a4fd5039466'
EXPORT_PREFIXES = ('example/', 'glassui-glass/', 'glassui-material/', 'glassui-ui/', 'glassui-blur/', 'glassui-core/', 'glassui-squircle/', 'glassui-preference/', 'glassui-nav/', 'glassui-window/', 'glassui-icons-symbol/')


def git(*args: str, cwd: Path = ANDROID_SOURCE, check: bool = True) -> str:
    proc = subprocess.run(['git', *args], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding='utf-8', errors='replace')
    if check and proc.returncode != 0:
        raise RuntimeError(proc.stderr or proc.stdout)
    return proc.stdout


def changed_files() -> list[str]:
    # Intent-to-add includes new source files in the diff; diffing against the pinned upstream
    # base keeps the export stable even after committing the Android workspace.
    untracked = [line[3:] for line in git('status', '--porcelain', '-uall').splitlines() if line.startswith('?? ')]
    if any(p.startswith(EXPORT_PREFIXES) and p.endswith(('.kt', '.kts')) for p in untracked):
        # Pass pathspecs instead of every untracked path: a full namespace rename produces
        # thousands of files, which exceeds the Windows command-line length limit.
        git('add', '-N', '--', *EXPORT_PREFIXES)
    raw = git('diff', '--name-status', BASE_COMMIT, '--', *EXPORT_PREFIXES)
    files: list[str] = []
    for line in raw.splitlines():
        parts = line.split('\t')
        if len(parts) < 2:
            continue
        status, path = parts[0], parts[-1]
        if status.startswith('D') or not path.endswith(('.kt', '.kts')):
            continue
        files.append(path)
    return sorted(set(files))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='verify overlay is in sync without writing')
    args = parser.parse_args()
    files = changed_files()
    expected = {ANDROID_SOURCE / rel for rel in files if (ANDROID_SOURCE / rel).exists()}
    expected_rel = {str(p.relative_to(ANDROID_SOURCE)).replace('\\', '/') for p in expected}
    missing_or_stale = []
    for src in sorted(expected):
        rel = src.relative_to(ANDROID_SOURCE)
        dst = OVERLAY / rel
        if not dst.exists() or dst.read_bytes() != src.read_bytes():
            missing_or_stale.append(str(rel).replace('\\', '/'))
    extra_kt = [
        str(p.relative_to(OVERLAY)).replace('\\', '/')
        for p in OVERLAY.rglob('*.kt')
        if str(p.relative_to(OVERLAY)).replace('\\', '/') not in expected_rel
    ]
    if args.check:
        if missing_or_stale or extra_kt:
            print('Overlay out of sync:', file=sys.stderr)
            for path in missing_or_stale:
                print(f'  stale/missing: {path}', file=sys.stderr)
            for path in extra_kt:
                print(f'  orphan: {path}', file=sys.stderr)
            return 1
        print(f'Overlay parity OK: {len(expected)} files')
        return 0

    for rel in extra_kt:
        (OVERLAY / rel).unlink()
        parent = (OVERLAY / rel).parent
        while parent != OVERLAY and parent.is_dir() and not any(parent.iterdir()):
            parent.rmdir()
            parent = parent.parent
    for src in sorted(expected):
        rel = src.relative_to(ANDROID_SOURCE)
        dst = OVERLAY / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)
    # Use pathspec globs instead of a file list so a full namespace rename does not exceed
    # the Windows command-line length limit.
    patch_specs = [
        f':(glob){prefix}**/*.{ext}'
        for prefix in EXPORT_PREFIXES
        for ext in ('kt', 'kts')
    ]
    patch_text = git('diff', BASE_COMMIT, '--binary', '--', *patch_specs)
    PATCH.write_text(patch_text, encoding='utf-8', newline='\n')
    print(f'Exported {len(expected)} files; patch bytes: {len(patch_text.encode("utf-8"))}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
