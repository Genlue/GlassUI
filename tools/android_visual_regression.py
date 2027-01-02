#!/usr/bin/env python3
"""Deterministic Android visual-regression runner for GlassUI on MuMu (adb + Pillow)."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_ADB = Path(os.environ.get('ANDROID_SDK_ROOT', r'C:\Users\25659\Android\Sdk')) / 'platform-tools' / 'adb.exe'

SPECS = [
    dict(name='01-home-light', page='home', dark=False),
    dict(name='02-home-dark', page='home', dark=True),
    dict(name='03-catalog-light', page='catalog', dark=False),
    dict(name='04-catalog-dark', page='catalog', dark=True),
    dict(name='05-settings-light', page='settings', dark=False),
    dict(name='06-settings-dark', page='settings', dark=True),
    dict(name='07-catalog-reduce-transparency', page='catalog', dark=True, reduce=True),
    dict(name='08-catalog-inactive-window', page='catalog', dark=True, inactive=True),
]

STATUS_BAR_CROP_PX = 96
PIXEL_DIFF_THRESHOLD = 0.06
MAX_MISMATCH_RATIO = 0.015


def run(cmd: list[str], timeout: int = 40) -> bytes:
    result = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
    if result.returncode != 0:
        raise RuntimeError(f'command failed ({result.returncode}): {cmd}\n{result.stderr.decode(errors="replace")}')
    return result.stdout


def launch(adb: str, serial: str, package: str, activity: str, spec: dict) -> None:
    common = ['-s', serial]
    run([adb, *common, 'shell', 'am', 'force-stop', package])
    cmd = [adb, *common, 'shell', 'am', 'start', '-W', '-S', '-n', f'{package}/{activity}', '--es', 'shot_page', spec['page']]
    cmd += ['--ez', 'shot_dark', 'true' if spec.get('dark') else 'false']
    cmd += ['--ef', 'shot_clarity', str(spec.get('clarity', 0.35))]
    cmd += ['--ez', 'shot_reduce', 'true' if spec.get('reduce') else 'false']
    cmd += ['--ez', 'shot_inactive', 'true' if spec.get('inactive') else 'false']
    run(cmd)
    time.sleep(spec.get('settle', 2.6))


def capture(adb: str, serial: str, path: Path) -> None:
    data = run([adb, '-s', serial, 'exec-out', 'screencap', '-p'])
    if not data.startswith(b'\x89PNG'):
        raise RuntimeError(f'screencap did not return PNG for {path.name}')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def compare(expected_path: Path, actual_path: Path, diff_path: Path) -> dict:
    expected = Image.open(expected_path).convert('RGB')
    actual = Image.open(actual_path).convert('RGB')
    if expected.size != actual.size:
        return dict(passed=False, reason=f'size mismatch: baseline={expected.size}, actual={actual.size}')
    width, height = expected.size
    crop_box = (0, min(STATUS_BAR_CROP_PX, height // 6), width, height)
    e = expected.crop(crop_box)
    a = actual.crop(crop_box)
    diff = ImageChops.difference(e, a)
    histograms = diff.split()
    total = e.width * e.height
    # Count pixels whose max channel delta exceeds the perceptual threshold.
    threshold = int(round(PIXEL_DIFF_THRESHOLD * 255))
    mismatched = 0
    r, g, b = histograms
    # Build a channel-max mask safely with Pillow's point/merge-free approach.
    diff_max = Image.new('L', diff.size, 0)
    for channel in (r, g, b):
        diff_max = ImageChops.lighter(diff_max, channel)
    mask = diff_max.point(lambda value: 255 if value >= threshold else 0)
    mismatched = sum(mask.histogram()[255:])
    ratio = mismatched / total
    diff_map = Image.new('RGB', diff.size, (0, 0, 0))
    diff_map.paste((255, 48, 48), mask=mask)
    overlay = Image.blend(a, diff_map, 0.55)
    overlay.save(diff_path)
    mean_abs = sum(sum(channel.histogram()[i] * i for i in range(256)) for channel in histograms) / (255 * total * 3)
    return dict(
        passed=ratio <= MAX_MISMATCH_RATIO,
        mismatch_ratio=round(ratio, 6),
        mean_abs_diff=round(mean_abs, 6),
        size=f'{width}x{height}',
        threshold=PIXEL_DIFF_THRESHOLD,
        max_ratio=MAX_MISMATCH_RATIO,
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--serial', default='emulator-5556')
    parser.add_argument('--adb', default=str(DEFAULT_ADB) if DEFAULT_ADB.exists() else (shutil.which('adb') or 'adb'))
    parser.add_argument('--package', default='com.glassui.gallery.debug')
    parser.add_argument('--activity', default='com.glassui.gallery.MainActivity')
    parser.add_argument('--baseline-dir', default='docs/android-baselines/mumu-5556')
    parser.add_argument('--output-dir', default='docs/android-audit/screens')
    parser.add_argument('--update', action='store_true', help='overwrite baselines with fresh captures')
    parser.add_argument('--only', default='', help='comma-separated spec name fragments')
    args = parser.parse_args()

    baseline_dir = (ROOT / args.baseline_dir).resolve()
    output_dir = (ROOT / args.output_dir).resolve()
    baseline_dir.mkdir(parents=True, exist_ok=True)
    output_dir.mkdir(parents=True, exist_ok=True)
    selected = [spec for spec in SPECS if not args.only or any(part in spec['name'] for part in args.only.split(','))]
    results = []
    failed = False
    for spec in selected:
        actual_path = output_dir / f"{spec['name']}.png"
        baseline_path = baseline_dir / f"{spec['name']}.png"
        diff_path = output_dir / f"diff-{spec['name']}.png"
        launch(args.adb, args.serial, args.package, args.activity, spec)
        capture(args.adb, args.serial, actual_path)
        if args.update or not baseline_path.exists():
            baseline_path.write_bytes(actual_path.read_bytes())
            outcome = dict(passed=True, baseline_updated=True)
        else:
            outcome = compare(baseline_path, actual_path, diff_path)
            if outcome['passed'] and diff_path.exists():
                diff_path.unlink()
            if not outcome['passed']:
                failed = True
        results.append(dict(name=spec['name'], **outcome))
        print(f"{spec['name']}: {'PASS' if outcome['passed'] else 'FAIL'} {outcome}")
    report = dict(serial=args.serial, package=args.package, baseline_dir=str(baseline_dir.relative_to(ROOT)), results=results, passed=not failed)
    report_path = ROOT / 'docs' / 'android-audit' / 'latest-visual-regression.json'
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    return 1 if failed else 0


if __name__ == '__main__':
    raise SystemExit(main())