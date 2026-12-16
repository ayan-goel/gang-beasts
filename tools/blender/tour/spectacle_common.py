"""Drawing units are metres. Gameplay Y is up and the positive Z side faces the main camera."""

from math import pi, cos, sin, atan2, hypot, tau
from random import Random
from pathlib import Path
from types import SimpleNamespace
import sys
import json

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'relay'))
from geometry import add, batches, box, curve, drum, finish, oval, ring, rod, text, up, Vector, bpy, linear

ROOT = Path(__file__).resolve().parents[3]
MAPS = {m['id']: m for m in json.loads((ROOT / 'assets/maps/tour.json').read_text())}
SET, LAMP = 'Set', 'Lights'
SIDES = (-1, 1)


class Stage:
    def __init__(self, key, hint, colors, sun):
        self.map = MAPS[key]
        self.key = key
        self.body = {}
        self.rng = Random(key)
        for obj in self.map['objects']:
            # Preserve the authored local centre for the network poses, even
            # on a wing or a cymbal that has a second moving parent.
            i = obj['id']
            x, y, z = obj['half']
            self.body[i] = SimpleNamespace(g=f'Body{i}', glow=f'Glow{i}', rig=f'Rig{i}',
                                           x=x, y=y, z=z, center=obj['center'], art=obj['art'])
        self.info = dict(name=self.map['tour']['name'], hint=hint, sunPosition=sun, actors=[])
        for name, value in zip(('sky', 'haze', 'sun', 'fill', 'floor'), colors, strict=True):
            self.info[name] = '#' + value

    def actor(self, mesh, at, *, spin=None, drift=None, period=None, loop=False, glow=False):
        fields = dict(mesh=mesh, at=at, spin=spin, drift=drift, period=period, loop=loop, glow=glow)
        self.info['actors'].append({k: v for k, v in fields.items() if v is not None and v is not False})


def line(g, a, b, w, c, bevel=0):
    """Flush paint stripe on a horizontal surface, oriented by its endpoints."""
    x, y, z = a
    u, v, t = b
    box(g, ((x+u)/2, (y+v)/2, (z+t)/2), (hypot(u-x, t-z), .006, w), c, bevel, -atan2(t-z, u-x))


def bolts(g, x, y, z, color, size=.037):
    for a in SIDES:
        for b in SIDES:
            drum(g, (a*x, y+.005, b*z), size, .009, color, 6)


def dots(g, p, q, n, r, c):
    for i in range(n):
        oval(g, Vector(p).lerp(Vector(q), i/(n-1)), (r,r,r), c, n=6)


def star(g, p, radius, color, points=5, ring_ratio=.54, *, floor=False):
    # A triangle fan keeps the icon concave after glTF triangulation.
    vertices, faces = [Vector(p)], []
    for i in range(2*points):
        a = pi/2 + i*pi/points
        r = radius * (ring_ratio if i % 2 else 1)
        v = Vector((r*cos(a), 0, -r*sin(a)) if floor else (r*cos(a), r*sin(a), 0))
        vertices.append(Vector(p) + v)
        faces.append((0, i+1, (i+1) % (2*points)+1))
    add(g, vertices, faces, color)


def hoop(g, center, r, tube, color, steps=44, depth=1):
    points = [Vector(center)+Vector((r*cos(i*tau/steps), r*sin(i*tau/steps), 0))*depth for i in range(steps+1)]
    curve(g, points, tube, color, 6)


def cable(a, b, sag, wire, bulb, n=15, tube=.026, radius=.074):
    def center(t):
        return Vector(a).lerp(Vector(b), t) - up*(4*sag*t*(1-t))
    curve(SET, [center(i / n) for i in range(n+1)], tube, wire, 6)
    for i in range(1, n):
        p = center(i/n)
        rod(SET, p, p-up*radius*1.65, radius*.32, wire, 6)
        oval(LAMP, p-up*radius*2, (radius, radius*1.36, radius), bulb[i%len(bulb)], n=6)


def layered_disk(g, x, y, z, rings, segments=28):
    for offset, (radius, color) in enumerate(rings):
        drum(g, (x,y+.005*offset,z), radius, .004, color, segments)


def perimeter(g, x, y, z, offset, width, c):
    for side in SIDES:
        box(g, (side*(x-offset),y,0), (width,.005,2*(z-offset)), c, 0)
        box(g, (0,y,side*(z-offset)), (2*(x-offset),.005,width), c, 0)


def disc(g, x, y, z, r, thickness, color, segments=24):
    rod(g, (x, y, z-thickness/2), (x, y, z+thickness/2), r, color, segments)


def skirt(g, loops, colors):
    """Tapered rock or metal hull from a stack of horizontal contours."""
    for j,(above,below) in enumerate(zip(loops,loops[1:])):
        n = len(above)
        pts = [*above,*below]
        for i in range(n):
            k = (i+1)%n
            indices = (i,k,k+n,i+n)
            col = colors[j][i%len(colors[j])]
            add(g, [pts[m] for m in indices], [(0,1,2,3)], col)
    add(g, loops[0], [tuple(reversed(range(len(loops[0]))))], colors[0][0])
    add(g, loops[-1], [tuple(range(len(loops[-1])))], colors[-1][0])


def fill_shadows():
    # Darken downward faces before export. This adds colour bounce on the
    # bevels even in the low graphics path with dynamic shadows disabled.
    for obj in bpy.context.scene.objects:
        if obj.name.startswith('Glow') or obj.name == LAMP:
            continue
        colors = obj.data.color_attributes.active_color
        if not colors:
            continue
        for i, v in enumerate(obj.data.vertices):
            f = max(0., -v.normal.z)
            if f > 0.:
                r,g,b,a = colors.data[i].color
                colors.data[i].color = (r*(1-f*.36), g*(1-f*.34), b*(1-f*.20), a)
