"""Build Sprout in Blender 4.2. Pass an output directory after --."""

from pathlib import Path
import sys
import math

import bpy
import bmesh
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from beast import Beast
from normal import bake
import rig_spec
import sdf


def blender_space(xyz):
    # Blender exports Y up. Undo that rotation once for geometry and bones.
    x, y, z = xyz
    return (float(x), -float(z), float(y))


def make_rig(centres):
    arm = bpy.data.armatures.new("Sprout")
    root = bpy.data.objects.new("Armature", arm)
    bpy.context.collection.objects.link(root)
    bpy.context.view_layer.objects.active = root
    bpy.ops.object.mode_set(mode="EDIT")
    for name in rig_spec.PARTS:
        # Siblings preserve the simulator's slot order. Physics supplies the full
        # world pose, so parenting limbs to one another would apply motion twice.
        bone = arm.edit_bones.new(name)
        bone.head = blender_space(centres[name])
        bone.tail = bone.head + type(bone.head)((0, 0, .08))
    bpy.ops.object.mode_set(mode="OBJECT")
    return root


def make_body(shape, spacing, budget):
    vertices, faces = sdf.surface_nets(shape.field, (-.7, -.1, -.32), (.7, 1.55, .32), spacing)
    mesh = bpy.data.meshes.new("SproutSurface")
    mesh.from_pydata(vertices.tolist(), [], faces.tolist())
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.to_mesh(mesh)
    bm.free()
    body = bpy.data.objects.new("Surface", mesh)
    bpy.context.collection.objects.link(body)
    bpy.context.view_layer.objects.active = body
    # Collapse before weighting and adding eyes. Decimating a closed lid destroys
    # its correspondence with the open eye and the morph no longer interpolates.
    mod = body.modifiers.new("Surface budget", "DECIMATE")
    mesh.calc_loop_triangles()
    mod.ratio = min(1., budget / len(mesh.loop_triangles))
    mod.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=mod.name)
    points = sdf.project(shape.field, np.asarray([v.co[:] for v in mesh.vertices]), 2)
    weights = shape.weights(points)
    faces = [tuple(f.vertices) for f in mesh.polygons]
    bpy.data.objects.remove(body, do_unlink=True)
    return shape.unpose(points, weights), faces, weights


def build(out, light):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    centres, _, links = rig_spec.load()
    shape = Beast(centres, links)
    body, faces, weights = make_body(shape, .024 if light else .017, 3250 if light else 7900)
    body_faces=len(faces)
    vertices = body.tolist()
    shut = body.tolist()
    weights = weights.tolist()
    slots = [0] * len(vertices)

    def detail(points, polys, colors, bone, closed=None):
        base = len(vertices)
        vertices.extend(points)
        shut.extend(points if closed is None else closed)
        faces.extend(tuple(base + i for i in poly) for poly in polys)
        slots.extend(colors)
        weights.extend([[float(name == bone) for name in rig_spec.PARTS]] * len(points))

    eyes, lids, polys, colors = shape.eyes(2 if light else 4, 10 if light else 16)
    # Face points are authored looking down -Z, reversing the disk winding.
    detail(eyes, [poly[::-1] for poly in polys], colors, "head", lids)

    def oval(pos, size, angle, slot, bone="head"):
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=10 if light else 16,
                                  v_segments=6 if light else 9, radius=1.)
        bm.verts.index_update()
        points = np.array([v.co[:] for v in bm.verts]) * size
        points = sdf.rotate_z(points, np.zeros(3), math.radians(angle)) + pos
        detail(points, [tuple(v.index for v in f.verts) for f in bm.faces],
               [slot] * len(points), bone)
        bm.free()

    # Separate tilted brow beans, cheek markings, a nose and a tiny mouth
    # read as a determined face even when the camera pulls back for a throw.
    for side in [-1,1]:
        oval((side*.100,1.328,-.232),(.058,.014,.015),side*14,1)
        oval((side*.158,1.175,-.215),(.046,.023,.014),-side*10,7)
        oval((side*.189,1.423,.006),(.092,.097,.081),side*17,0)
        oval((side*.196,1.433,-.056),(.05,.053,.023),side*17,2)
    oval((0,1.174,-.264),(.034,.022,.022),0,1)
    oval((.012,1.126,-.252),(.033,.010,.011),-9,1)
    for side,name in [(-1,'left'),(1,'right')]:
        oval((side*.128,.129,-.027),(.114,.112,.128),0,1,name+'_foot')
        oval((side*.128,.071,-.031),(.114,.046,.129),0,6,name+'_foot')
        oval((side*.315,.656,-.001),(.103,.039,.102),side*9,6,name+'_forearm')
    oval((0,1.012,0),(.265,.063,.257),0,1,'chest')
    oval((0,.977,0),(.267,.032,.254),0,2,'chest')
    oval((0,.88,-.225),(.091,.09,.033),0,6,'chest')
    oval((0,.88,-.253),(.047,.047,.016),0,8,'chest')

    rig = make_rig(centres)
    mesh = bpy.data.meshes.new("Sprout")
    mesh.from_pydata([blender_space(v) for v in vertices], [], faces)
    mesh.update()
    fighter = bpy.data.objects.new("Sprout", mesh)
    bpy.context.collection.objects.link(fighter)
    fighter.parent = rig
    fighter.modifiers.new("Body tracking", "ARMATURE").object = rig
    groups = [fighter.vertex_groups.new(name=name) for name in rig_spec.PARTS]
    for index, row in enumerate(weights):
        if not np.isclose(sum(row), 1.) or np.count_nonzero(row) > 4:
            raise ValueError(f"Invalid skin weights at {index}")
        for group, value in zip(groups, row):
            if value > 0:
                group.add([index], float(value), "REPLACE")
    uv = mesh.uv_layers.new(name="Kit")
    for face in mesh.polygons:
        face.use_smooth = True
        for idx in face.loop_indices:
            uv.data[idx].uv = ((slots[mesh.loops[idx].vertex_index] + .5) / 16., .5)
    bake(mesh,body_faces,out.with_suffix(".png"))
    fighter.shape_key_add(name="Basis")
    morph = fighter.shape_key_add(name="ClosedEyes")
    for point, target in zip(morph.data, shut):
        point.co = blender_space(target)
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_yup=True,
                              export_animations=False, export_morph=True,
                              export_morph_normal=True, export_materials="NONE")


if __name__ == "__main__":
    folder = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
    folder.mkdir(exist_ok=True, parents=True)
    for light in (True, False):
        build(folder / ("sprout-light.glb" if light else "sprout.glb"), light)
