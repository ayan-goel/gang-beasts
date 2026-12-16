"""Bake the painted steel, contact occlusion and evening light in Cycles."""
import bpy
from mathutils import Vector


def bake(out):
    scene = bpy.context.scene
    scene.render.engine = 'CYCLES'
    scene.cycles.device = 'CPU'
    scene.cycles.samples = 8
    scene.cycles.max_bounces = 2
    scene.render.bake.margin = 2
    scene.render.bake.use_clear = True
    # Mobile props and thin painted lines do not cast a permanent stain into
    # the deck. Only the fixed compressor pair belongs in the lightmap.
    for obj in list(scene.objects):
        obj.hide_render = obj.name not in ('Studio','Mast','Tanks','Wires','Steam')
    cooler = bpy.data.objects['Cooler']
    for side in [-1,1]:
        obj = cooler.copy()
        bpy.context.collection.objects.link(obj)
        obj.location = (side*3,-side*5.5,.55)
        obj.hide_render = False
    bpy.ops.mesh.primitive_plane_add(size=20)
    plane = bpy.context.object
    surface = bpy.data.materials.new('Salt stained enamel')
    surface.use_nodes = True
    plane.data.materials.append(surface)
    nodes, link = surface.node_tree.nodes, surface.node_tree.links.new
    nodes.clear()
    shader = nodes.new('ShaderNodeBsdfPrincipled')
    shader.inputs['Roughness'].default_value = .72
    link(shader.outputs[0],nodes.new('ShaderNodeOutputMaterial').inputs['Surface'])
    coord = nodes.new('ShaderNodeTexCoord')
    def grain(scale,detail):
        node = nodes.new('ShaderNodeTexNoise')
        node.inputs['Scale'].default_value = scale
        node.inputs['Detail'].default_value = detail
        node.inputs['Roughness'].default_value = .68
        link(coord.outputs['UV'],node.inputs['Vector'])
        return node.outputs['Fac']
    # Two frequencies retain the larger worn patches when the camera pulls
    # back and mipmaps remove the fine paint grain.
    mix = nodes.new('ShaderNodeMixRGB')
    mix.inputs[0].default_value = .33
    link(grain(6,6),mix.inputs[1])
    link(grain(148,3),mix.inputs[2])
    ramp = nodes.new('ShaderNodeValToRGB')
    low, high = ramp.color_ramp.elements
    low.position,low.color = .26,(.047,.087,.15,1.)
    high.position,high.color = .75,(.175,.302,.34,1.)
    mid = ramp.color_ramp.elements.new(.52)
    mid.color = (.083,.171,.226,1.)
    link(mix.outputs[0],ramp.inputs['Fac'])
    link(ramp.outputs[0],shader.inputs['Base Color'])
    target = nodes.new('ShaderNodeTexImage')
    nodes.active = target
    scene.world = bpy.data.worlds.new('Dusk')
    scene.world.use_nodes = True
    scene.world.node_tree.nodes.get('Background').inputs[0].default_value=(.5,.56,.96,1)
    bpy.ops.object.light_add(type='SUN',location=(-8,-6,6))
    sun = bpy.context.object
    sun.rotation_euler=Vector((.78,.45,-.56)).to_track_quat('-Z','Y').to_euler()
    sun.data.energy=3.4
    sun.data.angle=.18
    sun.data.color=(1.,.74,.43)
    bpy.ops.object.select_all(action='DESELECT')
    plane.select_set(True)
    bpy.context.view_layer.objects.active = plane
    for name,size,kind,passes in [('enamel',1024,'DIFFUSE',{'COLOR'}),('occlusion',512,'AO',set()),
                                  ('sunset',512,'DIFFUSE',{'DIRECT','INDIRECT'})]:
        image = bpy.data.images.new(name,width=size,height=size,alpha=False)
        target.image = image
        options = {'pass_filter':passes} if passes else {}
        bpy.ops.object.bake(type=kind, **options)
        image.filepath_raw = str(out/(name+'.png'))
        image.file_format = 'PNG'
        image.save()
