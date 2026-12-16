"""Read the physics rig straight from the engine source.

The renderer drives each bone from its physics body, so the mesh must be bound to
exactly these centres and names. Parsing rig.rs (rather than copying numbers) keeps
the asset from drifting when the engine rig changes.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RIG_RS = ROOT / 'crates/engine/src/beast/rig.rs'

# INVARIANT: this order is BodyPart::ALL; the renderer matches bone i to body i.
PARTS = [
    'head', 'chest', 'pelvis', 'left_upper_arm', 'right_upper_arm', 'left_forearm', 'right_forearm',
    'left_hand', 'right_hand', 'left_thigh', 'right_thigh', 'left_shin', 'right_shin', 'left_foot', 'right_foot',
]


def snake(name):
    return re.sub(r'(?<!^)([A-Z])', r'_\1', name).lower()


def load():
    """Return (centres, shapes, links) in metres, Y up, facing -Z."""
    text = RIG_RS.read_text()
    number = r'(-?[\d.]+)'
    vec = rf'\[\s*{number},\s*{number},\s*{number},?\s*\]'
    centres, shapes = {}, {}
    for m in re.finditer(rf'seg\(\s*BodyPart::(\w+),\s*{number},\s*{vec},\s*Shape::(\w+)\(([^)]*)\)', text):
        part = snake(m.group(1))
        centres[part] = tuple(float(m.group(i)) for i in (3, 4, 5))
        shapes[part] = (m.group(6), tuple(float(v) for v in m.group(7).split(',')))
    links = {}
    for m in re.finditer(rf'link\(\s*BodyPart::(\w+),\s*BodyPart::(\w+),\s*{vec}', text):
        links[snake(m.group(2))] = (snake(m.group(1)), tuple(float(m.group(i)) for i in (3, 4, 5)))
    # Fail loudly: a silently partial parse would export a skeleton the renderer rejects.
    if list(centres) != PARTS or set(links) != set(PARTS) - {'pelvis'}:
        raise SystemExit(f'rig.rs parse failed: {sorted(centres)} / {len(links)} links')
    return centres, shapes, links
