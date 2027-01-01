#!/usr/bin/env python3
"""Regenerates ``windows/glass-ui/src/icons/lucide_data.rs`` from Lucide.

The GlassUI Windows icon set is a verbatim subset of Lucide (https://lucide.dev,
lucide-static v0.469.0, ISC licence).  Each entry below maps a GlassUI ``Icon`` variant
to a Lucide icon name; the SVG geometry of that icon is flattened into SVG path ``d``
strings (``circle`` / ``rect`` / ``line`` / ``polyline`` / ``polygon`` / ``ellipse``
elements are rewritten as equivalent paths) and emitted into the Rust table.  The
Rust renderer (``glass-ui/src/icons/svg.rs``) parses those ``d`` strings with Direct2D
path geometry at runtime, so no SVG files ship with the crate.

Usage (from ``windows/glass-ui``)::

    python icons/gen_lucide.py            # fetch SVGs from unpkg (cached in %TEMP%)
    python icons/gen_lucide.py --offline  # reuse the cache only

The SVG cache lives in ``%TEMP%/glassui-lucide-cache``; only the generated Rust file
is checked in.  Font-independent, no third-party Python packages required.
"""
from __future__ import annotations

import argparse
import math
import os
import re
import sys
import tempfile
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

LUCIDE_VERSION = "0.469.0"
BASE_URL = f"https://unpkg.com/lucide-static@{LUCIDE_VERSION}/icons"

# (Rust variant, Lucide icon name, doc comment)
ICONS = [
    # --- navigation / general -------------------------------------------------
    ("Home", "house", "Home"),
    ("Grid", "layout-grid", "Grid / app launcher"),
    ("Sparkle", "sparkles", "Sparkles / AI"),
    ("Sparkles", "sparkles", "Alias of Sparkle"),
    ("Columns", "columns-2", "Two-column / layout"),
    ("Search", "search", "Search"),
    ("Bell", "bell", "Notifications"),
    ("Sliders", "sliders-horizontal", "Sliders / preferences"),
    ("Plus", "plus", "Add"),
    ("Minus", "minus", "Remove"),
    ("Minimize", "minus", "Minimise (traffic light)"),
    ("Close", "x", "Close"),
    ("Copy", "copy", "Copy"),
    ("Palette", "palette", "Palette / appearance"),
    ("Trash", "trash-2", "Delete"),
    ("Check", "check", "Check / confirm"),
    ("Share", "share-2", "Share"),
    ("Heart", "heart", "Favourite"),
    ("Bookmark", "bookmark", "Bookmark"),
    ("Play", "play", "Play"),
    ("Star", "star", "Star / featured"),
    ("Download", "download", "Download"),
    ("More", "ellipsis", "More"),
    ("Ellipsis", "ellipsis", "Alias of More"),
    ("Folder", "folder", "Folder"),
    ("FolderOpen", "folder-open", "Open folder"),
    ("Link", "link", "Link"),
    ("Refresh", "refresh-cw", "Refresh"),
    ("ChevronLeft", "chevron-left", "Chevron left"),
    ("ChevronUp", "chevron-up", "Chevron up"),
    ("ChevronDown", "chevron-down", "Chevron down"),
    ("ChevronRight", "chevron-right", "Chevron right"),
    # --- status / system ------------------------------------------------------
    ("Eye", "eye", "Visible"),
    ("EyeOff", "eye-off", "Hidden"),
    ("Info", "info", "Information"),
    ("Warning", "triangle-alert", "Warning"),
    ("Eyedropper", "pipette", "Eyedropper / colour picker"),
    ("Sun", "sun", "Light appearance"),
    ("Moon", "moon", "Dark appearance"),
    ("Lock", "lock", "Lock / secure"),
    ("Gear", "settings", "Settings"),
    ("SidebarLeft", "panel-left", "Left sidebar"),
    ("SidebarRight", "panel-right", "Right sidebar"),
    ("Clock", "clock", "Clock / recent"),
    ("User", "user", "User"),
    ("Users", "users", "Users / group"),
    # --- finance / commerce ---------------------------------------------------
    ("Wallet", "wallet", "Wallet"),
    ("CreditCard", "credit-card", "Payment card"),
    ("ShoppingCart", "shopping-cart", "Shopping cart"),
    ("ShoppingBag", "shopping-bag", "Shopping bag"),
    # --- travel / places ------------------------------------------------------
    ("Map", "map", "Map"),
    ("Location", "map-pin", "Location pin"),
    ("Pin", "pin", "Pin"),
    ("Briefcase", "briefcase", "Work / briefcase"),
    ("Bus", "bus", "Bus"),
    ("Bag", "shopping-bag", "Bag"),
    ("Cloud", "cloud", "Cloud"),
    ("Compass", "compass", "Compass / explore"),
    ("Globe", "globe", "Globe / language"),
    ("Calendar", "calendar", "Calendar"),
    ("Coffee", "coffee", "Coffee / break"),
    ("Plane", "plane", "Travel"),
    # --- design / tools -------------------------------------------------------
    ("Tag", "tag", "Tag"),
    ("Flag", "flag", "Flag / report"),
    ("Filter", "filter", "Filter"),
    ("Sort", "arrow-up-down", "Sort"),
    ("TrendUp", "trending-up", "Trend up"),
    ("TrendDown", "trending-down", "Trend down"),
    ("PieChart", "chart-pie", "Pie / pie chart"),
    ("Activity", "activity", "Activity / pulse"),
    ("Cursor", "mouse-pointer-2", "Selection pointer"),
    ("Undo", "undo-2", "Undo"),
    ("Redo", "redo-2", "Redo"),
    ("Rectangle", "square", "Rectangle tool"),
    ("Circle", "circle", "Ellipse tool"),
    ("Text", "type", "Text tool"),
    ("Sticky", "sticky-note", "Sticky note"),
    ("Line", "slash", "Line tool"),
    ("Image", "image", "Image"),
    ("Layers", "layers", "Layers"),
    ("Frame", "frame", "Artboard / frame"),
    ("Hand", "hand", "Pan / hand tool"),
    ("Pencil", "pencil", "Edit / compose"),
    # --- documents / office ---------------------------------------------------
    ("Book", "book", "Book"),
    ("BookOpen", "book-open", "Open book / docs"),
    ("Note", "notebook-pen", "Notes"),
    ("Save", "save", "Save"),
    ("Upload", "upload", "Upload"),
    ("ExternalLink", "external-link", "Open in new window"),
    ("Paperclip", "paperclip", "Attachment"),
    ("Printer", "printer", "Print"),
    ("Archive", "archive", "Archive"),
    ("Hash", "hash", "Channel / hash"),
    ("AtSign", "at-sign", "Mention"),
    ("MessageCircle", "message-circle", "Message / comment"),
    ("Mail", "mail", "Mail"),
    ("MailUnread", "mails", "Unread mail"),
    ("Send", "send", "Send"),
    ("Reply", "reply", "Reply"),
    ("ReplyAll", "reply-all", "Reply all"),
    ("Forward", "forward", "Forward"),
    # --- developer / system ---------------------------------------------------
    ("Code", "code-xml", "Source code"),
    ("Terminal", "square-terminal", "Terminal"),
    ("Database", "database", "Database"),
    ("Wifi", "wifi", "Wi-Fi"),
    ("Shield", "shield", "Shield / security"),
    ("Zap", "zap", "Fast / automation"),
    ("Gift", "gift", "Gift"),
    ("Music", "music", "Music"),
    ("Leaf", "leaf", "Nature / eco"),
    ("Flame", "flame", "Trending / hot"),
    ("Droplet", "droplet", "Liquid"),
    ("Volume", "volume-2", "Volume"),
    ("Mic", "mic", "Microphone"),
    ("Camera", "camera", "Camera"),
    ("Smile", "smile", "Smile / feedback"),
]

# Elements we know how to flatten into path data.
GEOMETRY_TAGS = ("path", "circle", "ellipse", "line", "polyline", "polygon", "rect")


def fmt(v: float) -> str:
    """Compact number formatting for SVG path data."""
    if abs(v - round(v)) < 1e-6:
        return str(int(round(v)))
    s = f"{v:.4f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def tag_name(el: ET.Element) -> str:
    return el.tag.split("}")[-1]


def attr(el: ET.Element, name: str, default: float = 0.0) -> float:
    v = el.attrib.get(name)
    if v is None:
        return default
    return float(v)


def circle_like(cx: float, cy: float, rx: float, ry: float) -> str:
    # Circles and ellipses are emitted as four cubic Bezier quarters (kappa = 4/3*tan(pi/8)),
    # which keeps the conversion independent of SVG arc flags.
    k = 0.5522847498307936
    kx, ky = rx * k, ry * k
    return (
        f"M {fmt(cx - rx)} {fmt(cy)} "
        f"C {fmt(cx - rx)} {fmt(cy - ky)} {fmt(cx - kx)} {fmt(cy - ry)} {fmt(cx)} {fmt(cy - ry)} "
        f"C {fmt(cx + kx)} {fmt(cy - ry)} {fmt(cx + rx)} {fmt(cy - ky)} {fmt(cx + rx)} {fmt(cy)} "
        f"C {fmt(cx + rx)} {fmt(cy + ky)} {fmt(cx + kx)} {fmt(cy + ry)} {fmt(cx)} {fmt(cy + ry)} "
        f"C {fmt(cx - kx)} {fmt(cy + ry)} {fmt(cx - rx)} {fmt(cy + ky)} {fmt(cx - rx)} {fmt(cy)} Z"
    )


def rect_path(x: float, y: float, w: float, h: float, rx: float, ry: float) -> str:
    if rx <= 0.0 and ry <= 0.0:
        return f"M {fmt(x)} {fmt(y)} H {fmt(x + w)} V {fmt(y + h)} H {fmt(x)} Z"
    rx = min(rx, w / 2.0)
    ry = min(ry if ry > 0.0 else rx, h / 2.0)
    return (
        f"M {fmt(x + rx)} {fmt(y)} "
        f"H {fmt(x + w - rx)} A {fmt(rx)} {fmt(ry)} 0 0 1 {fmt(x + w)} {fmt(y + ry)} "
        f"V {fmt(y + h - ry)} A {fmt(rx)} {fmt(ry)} 0 0 1 {fmt(x + w - rx)} {fmt(y + h)} "
        f"H {fmt(x + rx)} A {fmt(rx)} {fmt(ry)} 0 0 1 {fmt(x)} {fmt(y + h - ry)} "
        f"V {fmt(y + ry)} A {fmt(rx)} {fmt(ry)} 0 0 1 {fmt(x + rx)} {fmt(y)} Z"
    )


def points_path(points: str, close: bool) -> str:
    nums = [float(n) for n in re.findall(r"-?\d*\.?\d+(?:[eE][-+]?\d+)?", points)]
    if len(nums) < 4:
        return ""
    pts = list(zip(nums[0::2], nums[1::2]))
    d = f"M {fmt(pts[0][0])} {fmt(pts[0][1])} " + " ".join(
        f"L {fmt(px)} {fmt(py)}" for px, py in pts[1:]
    )
    return d + (" Z" if close else "")


def element_to_path(el: ET.Element) -> str:
    tag = tag_name(el)
    if tag == "path":
        return el.attrib.get("d", "").strip()
    if tag == "circle":
        return circle_like(attr(el, "cx"), attr(el, "cy"), attr(el, "r"), attr(el, "r"))
    if tag == "ellipse":
        return circle_like(attr(el, "cx"), attr(el, "cy"), attr(el, "rx"), attr(el, "ry"))
    if tag == "line":
        return f"M {fmt(attr(el, 'x1'))} {fmt(attr(el, 'y1'))} L {fmt(attr(el, 'x2'))} {fmt(attr(el, 'y2'))}"
    if tag == "polyline":
        return points_path(el.attrib.get("points", ""), close=False)
    if tag == "polygon":
        return points_path(el.attrib.get("points", ""), close=True)
    if tag == "rect":
        rx = attr(el, "rx", -1.0)
        ry = attr(el, "ry", -1.0)
        if rx < 0.0 and ry >= 0.0:
            rx = ry
        if ry < 0.0 and rx >= 0.0:
            ry = rx
        rx = max(rx, 0.0)
        ry = max(ry, 0.0)
        return rect_path(attr(el, "x"), attr(el, "y"), attr(el, "width"), attr(el, "height"), rx, ry)
    return ""


def svg_paths(svg_text: str) -> list[str]:
    root = ET.fromstring(svg_text)
    paths: list[str] = []
    for el in root.iter():
        if tag_name(el) in GEOMETRY_TAGS:
            d = element_to_path(el)
            if d:
                paths.append(" ".join(d.split()))
    return paths


def fetch(name: str, cache: Path, offline: bool) -> str:
    f = cache / f"{name}.svg"
    if not f.exists():
        if offline:
            raise SystemExit(f"missing cached Lucide icon: {name} ({f})")
        url = f"{BASE_URL}/{name}.svg"
        print(f"  fetch {url}")
        with urllib.request.urlopen(url, timeout=30) as r:
            data = r.read().decode("utf-8")
        f.write_text(data, encoding="utf-8")
    return f.read_text(encoding="utf-8")


def rust_escape(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"')


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--offline", action="store_true", help="only use the cached SVGs")
    ap.add_argument("--cache", default=os.path.join(tempfile.gettempdir(), "glassui-lucide-cache"))
    ap.add_argument(
        "--out",
        default=str(Path(__file__).resolve().parent.parent / "src" / "icons" / "lucide_data.rs"),
    )
    args = ap.parse_args()
    cache = Path(args.cache)
    cache.mkdir(parents=True, exist_ok=True)

    seen: dict[str, str] = {}
    entries: list[tuple[str, str, str, list[str]]] = []
    missing: list[str] = []
    for variant, lucide, doc in ICONS:
        if variant in seen:
            raise SystemExit(f"duplicate Rust variant {variant}")
        seen[variant] = lucide
        try:
            paths = svg_paths(fetch(lucide, cache, args.offline))
        except Exception as exc:  # noqa: BLE001 - report every failed icon at once
            missing.append(f"{variant} -> {lucide}: {exc}")
            continue
        if not paths:
            missing.append(f"{variant} -> {lucide}: no geometry")
            continue
        entries.append((variant, lucide, doc, paths))
    if missing:
        print("ERROR: could not resolve Lucide icons:", file=sys.stderr)
        for m in missing:
            print("  " + m, file=sys.stderr)
        return 1

    lines: list[str] = []
    lines.append("//! Lucide icon geometry — GENERATED FILE, DO NOT EDIT BY HAND.")
    lines.append("//!")
    lines.append(f"//! Source: Lucide <https://lucide.dev> (lucide-static v{LUCIDE_VERSION}), ISC licence.")
    lines.append("//! See `windows/glass-ui/icons/LICENSE-LUCIDE.txt`; regenerate with")
    lines.append("//! `python windows/glass-ui/icons/gen_lucide.py`.")
    lines.append("//!")
    lines.append("//! Every glyph is the verbatim Lucide 24x24 grid outline (stroke-width 2, round caps")
    lines.append("//! and joins), stored as SVG path `d` strings. `svg.rs` parses them into Direct2D")
    lines.append("//! path geometry and optically normalises each glyph to its ink bounding box.")
    lines.append("")
    lines.append("#![allow(clippy::match_same_arms)]")
    lines.append("#![allow(dead_code)]")
    lines.append("")
    lines.append("use super::super::primitives::Icon;")
    lines.append("")
    lines.append("/// One Lucide glyph: the Rust `Icon` variant it backs, its Lucide name and its path data.")
    lines.append("pub(crate) struct Glyph {")
    lines.append("    pub variant: Icon,")
    lines.append("    pub lucide: &'static str,")
    lines.append("    pub paths: &'static [&'static str],")
    lines.append("}")
    lines.append("")
    lines.append("/// Ordered table of every bundled glyph.")
    lines.append("pub(crate) static GLYPHS: &[Glyph] = &[")
    for i, (variant, lucide, doc, paths) in enumerate(entries):
        lines.append(f"    // {doc}")
        lines.append("    Glyph {")
        lines.append(f"        variant: Icon::{variant},")
        lines.append(f'        lucide: "{lucide}",')
        lines.append("        paths: &[")
        for p in paths:
            lines.append(f'            "{rust_escape(p)}",')
        lines.append("        ],")
        lines.append("    },")
    lines.append("];")
    lines.append("")
    lines.append("/// Number of bundled glyphs.")
    lines.append(f"pub(crate) const GLYPH_COUNT: usize = {len(entries)};")
    lines.append("")
    lines.append("/// Index of `icon` in [`GLYPHS`], or `None` for `Icon::Custom`.")
    lines.append("pub(crate) fn glyph_index(icon: Icon) -> Option<usize> {")
    lines.append("    match icon {")
    for i, (variant, _lucide, _doc, _paths) in enumerate(entries):
        if variant == "Sparkles" or variant == "Ellipsis":
            lines.append(f"        Icon::{variant} => Some({i}),")
        else:
            lines.append(f"        Icon::{variant} => Some({i}),")
    lines.append("        Icon::Custom(_) => None,")
    lines.append("    }")
    lines.append("}")
    lines.append("")

    out = Path(args.out)
    out.write_text("\n".join(lines), encoding="utf-8")
    print(f"wrote {out}: {len(entries)} glyphs, {sum(len(p) for *_, p in entries)} paths")
    return 0


if __name__ == "__main__":
    sys.exit(main())
