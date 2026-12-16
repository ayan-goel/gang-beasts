"""Batched Blender modelling tools. Scene coordinates use metres and Y up."""

from functools import lru_cache
from math import pi, sin, cos
from collections import defaultdict
import bpy
import bmesh
from mathutils import Vector, Matrix

batches = defaultdict(lambda: ([], [], []))
up = Vector((0, 1, 0))


@lru_cache(None)
def linear(color):
    rgb = [int(color[i:i+2], 16) / 255 for i in (0, 2, 4)]
    return tuple(c / 12.92 if c <= .04045 else ((c + .055) / 1.055)**2.4 for c in rgb)


def add(batch, points, polygons, color):
    vertices, faces, palette = batches[batch]
    start = len(vertices)
    vertices.extend((x, -z, y) for x, y, z in points)
    faces.extend(tuple(start + i for i in f) for f in polygons)
    palette.extend([linear(color)] * (len(vertices) - start))


def template(bm):
    bm.verts.index_update()
    vertices = [v.co.copy() for v in bm.verts]
    polys = [tuple(v.index for v in f.verts) for f in bm.faces]
    bm.free()
    return vertices, polys


@lru_cache(None)
def cuboid(size, bevel):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    bmesh.ops.scale(bm, vec=Vector(size), verts=list(bm.verts))
    if bevel:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=min(bevel, min(size)*.43),
                        segments=2 if bevel >= .035 else 1, affect='EDGES')
    return template(bm)


def box(batch, at, size, color, bevel=.02, angle=0, axis='Y'):
    points, faces = cuboid(tuple(size), bevel)
    t = Vector(at)
    rotation = Matrix.Rotation(angle, 3, axis)
    add(batch, (t + rotation @ p for p in points), faces, color)


@lru_cache(None)
def sphere(n):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=n, v_segments=max(4, n//2), radius=1.)
    return template(bm)


def oval(batch, at, radii, color, angle=0, axis='Z', n=10):
    points, faces = sphere(n)
    mat = Matrix.Rotation(angle, 3, axis) @ Matrix.Diagonal(Vector(radii))
    add(batch, (Vector(at) + mat @ p for p in points), faces, color)


@lru_cache(None)
def pipe(n, ratio):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=n,
                           radius1=1, radius2=ratio, depth=1)
    return template(bm)


def rod(batch, a, b, radius, color, segments=10, ratio=1.):
    a, b = Vector(a), Vector(b)
    points, faces = pipe(segments, ratio)
    mat = (b-a).to_track_quat('Z', 'Y').to_matrix() @ Matrix.Diagonal(Vector((radius, radius, (b-a).length)))
    mid = (a+b) * .5
    add(batch, (mid+mat @ p for p in points), faces, color)


def drum(batch, at, radius, height, color, segments=16, ratio=1.):
    p = Vector(at)
    rod(batch, p - up * height/2, p + up * height/2, radius, color, segments, ratio)


def curve(batch, points, radius, color, segments=7):
    for a,b in zip(points, points[1:]):
        rod(batch, a, b, radius, color, segments)


def ring(batch, at, radius, width, color, start=0, arc=2*pi, segments=64):
    # A single strip keeps painted arcs flush at joints, even under a low camera.
    points, faces = [], []
    for i in range(segments+1):
        angle = start + i*arc/segments
        for r in (radius-width/2, radius+width/2):
            points.append(Vector(at)+Vector((r*cos(angle),0,r*sin(angle))))
        if i:
            k=2*i
            faces.append((k-2,k,k+1,k-1))
    add(batch, points, faces, color)


def text(batch, at, words, width, color, *, floor=False, slant=0, depth=.022):
    font = bpy.data.curves.new('Lettering','FONT')
    font.body, font.align_x, font.align_y = words, 'CENTER', 'CENTER'
    font.font = bpy.data.fonts.load('/usr/share/fonts/truetype/lato/Lato-Black.ttf', check_existing=True)
    font.extrude, font.bevel_depth, font.resolution_u, font.shear = (0 if floor else depth), 0, 4, slant
    obj = bpy.data.objects.new('Type',font)
    bpy.context.collection.objects.link(obj)
    deps = bpy.context.evaluated_depsgraph_get()
    geom = bpy.data.meshes.new_from_object(obj.evaluated_get(deps))
    scale = width / max(.01,obj.dimensions.x)
    def orient(v):
        x,y,z = v.co
        return Vector(at) + Vector((x,z*.05,-y) if floor else (x,y,z)) * scale
    add(batch, (orient(v) for v in geom.vertices), [f.vertices[:] for f in geom.polygons],color)
    bpy.data.objects.remove(obj,do_unlink=True)
    bpy.data.meshes.remove(geom)


def finish():
    # Each static group exports as one primitive. Only objects that move
    # independently, glow, or disappear at a distance get their own draw.
    for name,(vertices,faces,colors) in batches.items():
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(vertices,[],faces)
        mesh.update()
        attr = mesh.color_attributes.new(name='Color',type='BYTE_COLOR',domain='POINT')
        attr.data.foreach_set('color', [v for rgb in colors for v in (*rgb,1.)])
        obj = bpy.data.objects.new(name,mesh)
        bpy.context.collection.objects.link(obj)
        mesh.calc_loop_triangles()
        print(name,len(mesh.loop_triangles),'triangles')
