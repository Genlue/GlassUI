#!/usr/bin/env python3
"""Generate Android optical token tables from the canonical Rust token source."""

from __future__ import annotations

import argparse
import ast
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CANONICAL = ROOT / 'glass-native' / 'glass-core' / 'src' / 'tokens.rs'
OUTPUT = (
    ROOT / 'glassui' / 'glassui-material' / 'src' / 'commonMain' / 'kotlin' / 'top' / 'yukonga'
    / 'glassui' / 'kmp' / 'material' / 'internal' / 'GlassTokensGenerated.kt'
)

ROLE_FIELDS = [
    'blur_min_dp',
    'blur_max_dp',
    'tint_min_light',
    'tint_max_light',
    'tint_min_dark',
    'tint_max_dark',
    'refr_clear_dp',
    'refr_tinted_dp',
    'sat_clear',
    'sat_tinted',
    'corner_radius_dp',
    'tint_rgb_light',
    'tint_rgb_dark',
]


def float_text(value: float) -> str:
    if not math.isfinite(value):
        raise ValueError('non-finite token')
    text = f'{value:.6f}'.rstrip('0').rstrip('.')
    if text in ('', '-0'):
        text = '0'
    return f'{text}f'


def evaluate(expr: str, constants: dict[str, float]) -> float:
    expr = expr.strip()
    expr = re.sub(r'\s+as\s+f(?:32|64)\b', '', expr)
    expr = re.sub(r'\bSelf::([A-Z0-9_]+)\b', lambda m: repr(constants[m.group(1)]), expr)
    expr = re.sub(r'(\d(?:_\d)*)\.(?![\d])', r'\1.0', expr)
    tree = ast.parse(expr, mode='eval')

    def visit(node: ast.AST) -> float:
        if isinstance(node, ast.Expression):
            return visit(node.body)
        if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
            return float(node.value)
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.UAdd, ast.USub)):
            value = visit(node.operand)
            return value if isinstance(node.op, ast.UAdd) else -value
        if isinstance(node, ast.BinOp) and isinstance(node.op, (ast.Add, ast.Sub, ast.Mult, ast.Div)):
            left, right = visit(node.left), visit(node.right)
            if isinstance(node.op, ast.Add):
                return left + right
            if isinstance(node.op, ast.Sub):
                return left - right
            if isinstance(node.op, ast.Mult):
                return left * right
            return left / right
        raise ValueError(f'unsupported token expression: {expr!r}')

    return visit(tree)


def parse_source(source: str):
    constants: dict[str, float] = {}
    colors: dict[str, tuple[float, float, float, float]] = {}
    block = source.split('impl LiquidGlassTokens {', 1)[1].split('\n}', 1)[0]

    color_pattern = re.compile(
        r'pub const (\w+): ColorF = ColorF::rgba\(([^;]+?)\);', re.S
    )
    for match in color_pattern.finditer(block):
        name, raw = match.group(1), match.group(2)
        parts = [p.strip() for p in raw.split(',')]
        if len(parts) != 4:
            raise ValueError(f'cannot parse ColorF token {name}')
        colors[name] = tuple(evaluate(p, constants) for p in parts)  # type: ignore[assignment]

    scalar_pattern = re.compile(r'pub const (\w+): f32 = ([^;]+);')
    for match in scalar_pattern.finditer(block):
        name, raw = match.group(1), match.group(2)
        raw = re.sub(r'//.*', '', raw).strip()
        constants[name] = evaluate(raw, constants)

    role_pattern = re.compile(
        r'Self::(\w+) => GlassClarityRange \{(.*?)\},', re.S
    )
    ranges_block = source.split('impl GlassSurfaceRole {', 1)[1]
    ranges: dict[str, dict[str, float]] = {}
    for match in role_pattern.finditer(ranges_block):
        name, body = match.group(1), match.group(2)
        fields: dict[str, float] = {}
        for field in ROLE_FIELDS:
            found = re.search(rf'{field}: ([^,]+),', body)
            if not found:
                raise ValueError(f'missing {field} in role {name}')
            fields[field] = evaluate(found.group(1), constants)
        ranges[name] = fields

    all_match = re.search(r'pub const ALL: \[Self; Self::COUNT\] = \[(.*?)\];', ranges_block, re.S)
    if not all_match:
        raise ValueError('cannot find GlassSurfaceRole::ALL')
    order = re.findall(r'Self::(\w+)', all_match.group(1))
    if len(order) != 12 or set(order) != set(ranges):
        raise ValueError(f'role table is not the canonical 12 roles: {order}')

    return constants, colors, [(name, ranges[name]) for name in order]


def render(source: str) -> str:
    constants, colors, roles = parse_source(source)
    lines: list[str] = [
        '// Copyright 2026, compose-miuix-ui contributors',
        '// SPDX-License-Identifier: Apache-2.0',
        '',
        '// GENERATED FILE — DO NOT EDIT.',
        '// Source: glass-native/glass-core/src/tokens.rs',
        '// Regenerate: python tools/sync_glass_tokens.py',
        '// Verify: python tools/sync_glass_tokens.py --check',
        '',
        'package top.yukonga.glassui.kmp.material.internal',
        '',
        '/** Constants mirrored 1:1 from Windows glass-core/src/tokens.rs. */',
        'internal object GlassTokensGenerated {',
    ]
    for name in sorted(constants):
        lines.append(f'    const val {name}: Float = {float_text(constants[name])}')
    for name in sorted(colors):
        r, g, b, a = colors[name]
        lines.extend([
            f'    const val {name}_R: Float = {float_text(r)}',
            f'    const val {name}_G: Float = {float_text(g)}',
            f'    const val {name}_B: Float = {float_text(b)}',
            f'    const val {name}_A: Float = {float_text(a)}',
        ])
    lines.extend([
        '}',
        '',
        '/** Endpoint table for one semantic surface role (0f ultra-clear .. 1f tinted). */',
        'data class GlassRoleRangeToken(',
        '    val blurMinDp: Float,',
        '    val blurMaxDp: Float,',
        '    val tintMinLight: Float,',
        '    val tintMaxLight: Float,',
        '    val tintMinDark: Float,',
        '    val tintMaxDark: Float,',
        '    val refrClearDp: Float,',
        '    val refrTintedDp: Float,',
        '    val satClear: Float,',
        '    val satTinted: Float,',
        '    val cornerRadiusDp: Float,',
        '    val tintRgbLight: Long,',
        '    val tintRgbDark: Long,',
        ')',
        '',
        'internal object GlassRoleRangesGenerated {',
    ])
    for name, fields in roles:
        lines.extend([
            f'    val {name}: GlassRoleRangeToken = GlassRoleRangeToken(',
            f'        blurMinDp = {float_text(fields["blur_min_dp"])},',
            f'        blurMaxDp = {float_text(fields["blur_max_dp"])},',
            f'        tintMinLight = {float_text(fields["tint_min_light"])},',
            f'        tintMaxLight = {float_text(fields["tint_max_light"])},',
            f'        tintMinDark = {float_text(fields["tint_min_dark"])},',
            f'        tintMaxDark = {float_text(fields["tint_max_dark"])},',
            f'        refrClearDp = {float_text(fields["refr_clear_dp"])},',
            f'        refrTintedDp = {float_text(fields["refr_tinted_dp"])},',
            f'        satClear = {float_text(fields["sat_clear"])},',
            f'        satTinted = {float_text(fields["sat_tinted"])},',
            f'        cornerRadiusDp = {float_text(fields["corner_radius_dp"])},',
            f'        tintRgbLight = 0x{int(fields["tint_rgb_light"]):06X}L,',
            f'        tintRgbDark = 0x{int(fields["tint_rgb_dark"]):06X}L,',
            '    )',
        ])
    lines.extend([
        '    val all: List<GlassRoleRangeToken> = listOf(',
        *[f'        {name},' for name, _ in roles],
        '    )',
        '}',
        '',
    ])
    return '\n'.join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='fail if generated Kotlin is stale')
    args = parser.parse_args()
    rendered = render(CANONICAL.read_text(encoding='utf-8'))
    if args.check:
        if not OUTPUT.exists() or OUTPUT.read_text(encoding='utf-8') != rendered:
            print(f'Token drift: {OUTPUT} is stale. Run tools/sync_glass_tokens.py', file=sys.stderr)
            return 1
        print(f'Token parity OK: {OUTPUT.relative_to(ROOT)}')
        return 0
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(rendered, encoding='utf-8', newline='\n')
    print(f'Wrote {OUTPUT.relative_to(ROOT)}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())