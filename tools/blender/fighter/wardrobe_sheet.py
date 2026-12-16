"""Render the tour's 24 looks from the pre-compression Blender exports.

Run after fighter/bake.sh with Blender's -- argument followed by the source
folder containing sprout.glb and wardrobe.glb, the output PNG and optional width.
"""
from functools import lru_cache
from math import sin, cos, pi
from pathlib import Path
import re
import sys

import bpy
from mathutils import Vector, Matrix

ROOT = Path(__file__).resolve().parents[3]
args = sys.argv[sys.argv.index("--") + 1:]
source, output = Path(args[0]).resolve(), Path(args[1]).resolve()
width = int(args[2]) if len(args) > 2 else 2160
# Pull names from the selector, keeping the contact sheet in game order.
catalog = (ROOT / "web/src/rendering/relay/Wardrobe.ts").read_text()
looks = re.findall(r"\['(\w+)', '([^']+)', '#([0-9a-f]+)'\]", catalog)
if len(looks) != 24:
    raise ValueError("The 6 × 4 contact sheet expects exactly 24 named outfits")

bpy.ops.wm.read_factory_settings(use_empty=True)
for filename in ["sprout.glb", "wardrobe.glb"]:
    bpy.ops.import_scene.gltf(filepath=str(source/filename))
for obj in bpy.context.scene.objects:
    obj.hide_render=True

def rgb(code):
    def channel(n):
        c=int(code[n:n+2],16)/255
        return ((c+.055)/1.055)**2.4 if c > .04045 else c/12.92
    return (channel(0),channel(2),channel(4),1)


def mesh_obj(name, mesh):
    obj=bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    return obj


@lru_cache(None)
def ink(code):
    mat = bpy.data.materials.new("Print " + code)
    mat.use_nodes = True
    tree = mat.node_tree
    emit = tree.nodes.new("ShaderNodeEmission")
    emit.inputs[0].default_value=rgb(code)
    tree.links.new(emit.outputs[0],tree.nodes['Material Output'].inputs['Surface'])
    return mat


def quad(name, points, mat):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(points,[],[list(range(len(points)))])
    mesh.materials.append(mat)
    return mesh_obj(name,mesh)


def rect(x,y,w,h,color,depth=-1.8,slant=0):
    quad("Print",[(x-w/2-slant,y-h/2,depth),(x+w/2-slant,y-h/2,depth),
                  (x+w/2+slant,y+h/2,depth),(x-w/2+slant,y+h/2,depth)],ink(color))


def label(text,x,y,size,color,align='CENTER',slant=0,spacing=1.,weight='Black',depth=1.2):
    c=bpy.data.curves.new('Label','FONT')
    c.font=bpy.data.fonts.load('/usr/share/fonts/truetype/lato/Lato-'+weight+'.ttf',check_existing=True)
    c.align_x=align
    c.align_y='CENTER'
    c.size=size
    c.space_character=spacing
    c.shear=slant
    c.body=text
    c.materials.append(ink(color))
    obj=mesh_obj('Type',c)
    obj.location=(x,y,depth)


@lru_cache(None)
def clay(code):
    mat=bpy.data.materials.new("Clay "+code)
    mat.use_nodes=True
    tree=mat.node_tree
    bsdf=tree.nodes['Principled BSDF']
    if code=='Outfit':
        c=tree.nodes.new('ShaderNodeVertexColor')
        c.layer_name='Color'
        tree.links.new(c.outputs['Color'],bsdf.inputs['Base Color'])
    else:
        bsdf.inputs['Base Color'].default_value=rgb(code)
    bsdf.inputs['Roughness'].default_value=.38 if code=='Outfit' else .305
    bsdf.inputs['Coat Weight'].default_value=.13
    bsdf.inputs['Coat Roughness'].default_value=.28
    bsdf.inputs['Specular IOR Level'].default_value=.31
    return mat


def ground(x,y):
    # The shadow dissolves into the paper. Concentric rings keep the gradient
    # smooth under the feet even at half-size review resolution.
    colors=['ba9f98','c8ada0','e1c8ae','f7e3c6','fff3d9']
    points=[(x,y,-.85)]
    faces=[]
    steps=36
    for k in range(1,len(colors)):
        for j in range(steps):
            a=j*2*pi/steps
            points.append((x+k*.134*cos(a),y+k*.021*sin(a),-.85))
            i=(k-1)*steps+j+1
            nxt=(k-1)*steps+(j+1)%steps+1
            faces.append((0,i,nxt) if k==1 else (i-steps,i,nxt,nxt-steps))
    mesh=bpy.data.meshes.new('Shadow')
    mesh.from_pydata(points,[],faces)
    attr=mesh.color_attributes.new(name='Shadow',type='BYTE_COLOR',domain='POINT')
    for i,entry in enumerate(attr.data):
        entry.color=rgb(colors[0 if i==0 else 1+(i-1)//steps])
    mesh.materials.append(shadow)
    mesh_obj('Ground',mesh)


shadow=ink('000001')
shadow_color=shadow.node_tree.nodes.new('ShaderNodeVertexColor')
shadow_color.layer_name='Shadow'
shadow.node_tree.links.new(shadow_color.outputs['Color'],shadow.node_tree.nodes['Emission'].inputs[0])

# All components retain the game's absolute head/chest origins. Rotate to
# face the orthographic camera with a slight overhead angle on the hats.
pitch=.115
frame=Matrix(((-1,0,0),(0,-sin(pitch),cos(pitch)),(0,cos(pitch),sin(pitch)))).to_4x4()
body=bpy.data.objects['Sprout'].data
colors=['ef463b','2195ed','ad5de3','48b79f','ed6944','64c889','db4282','386fe7',
        'ef7129','2583eb','d95cb8','23bbbd','8045d5','df433e','23bdb5','d65c9b',
        '4790e3','ef683a','167aab','41c78a','ed6770','885ed4','2793d3','ec4d37']
dark='281f43'
paper='fff3d9'
gold='ffd456'
rule='e9d5b9'
rect(0,0,12.1,11,paper,-2)
rect(0,4.8,12.2,1.23,dark,-1.9)
rect(0,4.17,12.2,.06,'fa704b')
label('JELLY',-5.53,4.855,.781,gold,'LEFT',.15,.96)
label('WARDROBE',-3.87,4.855,.781,paper,'LEFT',.15,.96)
for i,c in enumerate(['f65963',gold,'60d5e0']):
    rect(2.71+i*.215,4.8,.151,.586,c,-1.74,.117)
label('24 LOOKS',5.52,4.923,.376,paper,'RIGHT',.04,1.05)
label('MELEE   /   TOUR EDITION',5.52,4.558,.14,'7bdeda','RIGHT',0,1.19)
for i in range(5):
    rect(-3.78+i*1.89,-.54,.009,9.08,rule)
for i in range(3):
    rect(0,1.803-i*2.3,11.1,.008,rule)

for index,(stem,name,accent) in enumerate(looks):
    col,row=index%6,index//6
    x=(col-2.5)*1.89
    y=2.262-row*2.3
    root=Matrix.Translation((x,y,0)) @ frame @ Matrix.Rotation((2.5-col)*.083,4,'Z')
    base=body.copy()
    for c in [colors[index],dark,'fff8eb']:
        base.materials.append(clay(c))
    for face in base.polygons:
        uv=base.uv_layers[0].data[face.loop_start].uv
        face.material_index={0:0,1:1,6:2}[int(uv.x*16)]
    obj=mesh_obj(name,base)
    obj.matrix_world=root
    if stem!='Bare':
        for suffix,height in [('Head',1.24),('Chest',.88)]:
            piece=bpy.data.objects[stem+suffix].data
            piece.materials.append(clay('Outfit'))
            obj=mesh_obj(name+suffix,piece)
            obj.matrix_world=root @ Matrix.Translation((0,0,height))
        # Follow the slight taper of the belly under the printed chest ring.
        points,faces=[],[]
        for j in range(40):
            a=j*2*pi/40
            for r in [.068,.086]:
                px=r*cos(a)
                pz=.77+r*sin(a)/1.2
                py=.94*((.335-(pz-.595)*.049/.619)**2-px*px)**.5+.011
                points.append((px,py,pz))
            faces.append((j*2,(j*2+1),(j*2+3)%80,(j*2+2)%80))
        mesh=bpy.data.meshes.new('Print')
        mesh.from_pydata(points,[],faces)
        mesh.materials.append(clay(accent))
        mesh_obj('Chest mark',mesh).matrix_world=root
    ground(x,y+.016)
    rect(x,y-.236,1.62,.295,dark,-1.69,.034)
    rect(x-.594,y-.236,.355,.295,gold,-1.52,.034)
    label(str(index+1).zfill(2),x-.593,y-.233,.2,dark)
    label(name,x+.168,y-.233,.217,paper,spacing=.99)
    # Small colour slashes repeat the main banner rhythm along each index.
    rect(x-.809,y-.236,.063,.295,colors[index],-1.44,.034)

scene=bpy.context.scene
bpy.ops.object.camera_add(location=(0,0,20))
cam=bpy.context.object
cam.data.type='ORTHO'
cam.data.ortho_scale=12
scene.camera=cam
scene.world=bpy.data.worlds.new('Softbox')
scene.world.use_nodes=True
scene.world.node_tree.nodes['Background'].inputs['Color'].default_value=(.51,.56,.72,1)
scene.world.node_tree.nodes['Background'].inputs['Strength'].default_value=.63
for angle,color,energy in [((-.6,.9,1.25),(1.,.89,.74),2.75),((.69,.72,-.35),(.68,.88,1.),2.3),
                           ((.45,.03,1.),(1.,.65,.58),.68)]:
    bpy.ops.object.light_add(type='SUN')
    sun=bpy.context.object
    sun.rotation_euler=(-Vector(angle)).to_track_quat('-Z','Y').to_euler()
    sun.data.angle=.43
    sun.data.energy=energy
    sun.data.color=color

# Printed swatches are emissive but must not tint the actual stage palette.
for obj in scene.objects:
    if obj.name.startswith(('Type','Print','Ground')):
        obj.visible_diffuse=False
        obj.visible_glossy=False
        obj.visible_shadow=False
scene.render.engine='CYCLES'
scene.cycles.samples=8 if width>1200 else 3
scene.cycles.max_bounces=2
scene.cycles.use_denoising=True
scene.cycles.seed=99
scene.render.resolution_x=width
scene.render.resolution_y=round(width*.9)
scene.render.resolution_percentage=100
scene.view_settings.view_transform='Standard'
scene.render.image_settings.file_format='PNG'
scene.render.image_settings.color_mode='RGB'
scene.render.filepath=str(output)
bpy.ops.render.render(write_still=True)
