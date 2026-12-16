"""Small Cycles previews with the authored colours and starting poses."""

from math import radians, sin, cos
from spectacle_common import bpy, Vector, linear


def point(p):
    x,y,z=p
    return Vector((x,-z,y))


def render(stage, folder):
    scene=bpy.context.scene
    scene.render.engine='CYCLES'
    scene.cycles.samples=2
    scene.cycles.max_bounces=1
    scene.cycles.use_denoising=True
    scene.render.resolution_x=720
    scene.render.resolution_y=408
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    scene.world=bpy.data.worlds.new('Sky')
    scene.world.use_nodes=True
    sky=scene.world.node_tree.nodes.get('Background')
    sky.inputs[0].default_value=(*linear(stage.info['sky'][1:]),1.)
    sky.inputs[1].default_value=.7
    scene.view_settings.view_transform='AgX'
    scene.view_settings.look='AgX - Medium High Contrast'
    mats=[]
    for kind in ['Diffuse','Emission']:
        mat=bpy.data.materials.new(kind)
        mat.use_nodes=True
        nodes=mat.node_tree.nodes
        col=nodes.new('ShaderNodeVertexColor')
        col.layer_name='Color'
        shader=nodes.get('Principled BSDF') if kind=='Diffuse' else nodes.new('ShaderNodeEmission')
        if kind=='Emission':
            shader.inputs['Strength'].default_value=2.4
        mat.node_tree.links.new(col.outputs[0],shader.inputs[0])
        mat.node_tree.links.new(shader.outputs[0],nodes.get('Material Output').inputs[0])
        mats.append(mat)

    for obj in list(scene.objects):
        for prefix in ['Body','Glow','Rig']:
            if obj.name.startswith(prefix):
                obj.location=point(stage.body[int(obj.name[len(prefix):])].center)
        actors=[a for a in stage.info['actors'] if a['mesh']==obj.name]
        if actors:
            obj.location=point(actors[0]['at'])
            for a in actors[1:]:
                other=obj.copy()
                other.location=point(a['at'])
                bpy.context.collection.objects.link(other)
        emissive=obj.name.startswith('Glow') or obj.name=='Lights' or (actors and actors[0].get('glow'))
        obj.data.materials.append(mats[1 if emissive else 0])
    water=stage.map['tour'].get('water')
    if water is not None:
        bpy.ops.mesh.primitive_plane_add(size=200, location=(0,0,water))
        mat=bpy.data.materials.new('Sea')
        mat.diffuse_color=(.04,.24,.32,1)
        bpy.context.object.data.materials.append(mat)

    bpy.ops.object.light_add(type='SUN')
    sun=bpy.context.object
    sun.rotation_euler=(-point(stage.info['sunPosition'])).to_track_quat('-Z','Y').to_euler()
    sun.data.energy=3.
    sun.data.color=linear(stage.info['sun'][1:])
    sun.data.angle=.12
    bpy.ops.object.camera_add()
    cam=bpy.context.object
    scene.camera=cam
    cam.data.angle_y=radians(40)
    cam.data.lens=28.
    for name,d,angle,yaw,h in [('wide',23,.39,.57,0),('play',7.5,.235,.57,1.12)]:
        target=Vector((0.,0.,h))
        cam.location=target+point((d*cos(angle)*sin(yaw),d*sin(angle),d*cos(angle)*cos(yaw)))
        cam.rotation_euler=(target-cam.location).to_track_quat('-Z','Y').to_euler()
        scene.render.filepath=str(folder/(stage.key+'-'+name+'.png'))
        bpy.ops.render.render(write_still=True)
