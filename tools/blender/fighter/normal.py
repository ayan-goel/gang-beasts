"""Transfer the subdivided clay surface onto each game mesh in Cycles."""
import bpy


def bake(mesh, body_faces, output):
    # Bake only the continuous skin. The eyes and accessories sample the
    # neutral margin instead of picking up seams from the clay underneath.
    base = mesh.copy()
    low = bpy.data.objects.new('Cage',base)
    bpy.context.collection.objects.link(low)
    bpy.ops.object.select_all(action='DESELECT')
    low.select_set(True)
    bpy.context.view_layer.objects.active=low
    import bmesh
    bm=bmesh.new()
    bm.from_mesh(base)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm,geom=list(bm.faces)[body_faces:],context='FACES')
    bm.to_mesh(base)
    bm.free()
    uv=base.uv_layers.new(name='Skin')
    base.uv_layers.active=uv
    uv.active_render=True
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.smart_project(angle_limit=1.10,island_margin=.012)
    bpy.ops.object.mode_set(mode='OBJECT')
    target=mesh.uv_layers.new(name='Skin')
    for idx,loop in enumerate(target.data):
        loop.uv=base.uv_layers['Skin'].data[idx].uv*.95 if idx<len(base.loops) else (.985,.985)
    for loop in base.uv_layers['Skin'].data:
        loop.uv*=.95
    high=low.copy()
    high.data=base.copy()
    bpy.context.collection.objects.link(high)
    sub=high.modifiers.new('Polished forms','SUBSURF')
    sub.levels=sub.render_levels=2
    texture=bpy.data.textures.new('Clay tooth',type='CLOUDS')
    texture.noise_scale=.028
    texture.noise_depth=2
    detail=high.modifiers.new('Micro dimples','DISPLACE')
    detail.texture=texture
    detail.strength=.0033
    mat=bpy.data.materials.new('Tangent space')
    mat.use_nodes=True
    base.materials.append(mat)
    target_image=bpy.data.images.new('Clay',width=512,height=512,alpha=False)
    target_image.colorspace_settings.name='Non-Color'
    node=mat.node_tree.nodes.new('ShaderNodeTexImage')
    node.image=target_image
    mat.node_tree.nodes.active=node
    scene=bpy.context.scene
    scene.render.engine='CYCLES'
    scene.cycles.samples=1
    high.select_set(True)
    bpy.ops.object.bake(type='NORMAL', use_selected_to_active=True, margin=3,
                        cage_extrusion=.014, max_ray_distance=.028)
    target_image.filepath_raw=str(output)
    target_image.file_format='PNG'
    target_image.save()
    for item in [low,high]:
        bpy.data.objects.remove(item,do_unlink=True)
    mesh.uv_layers.active_index=0
    mesh.uv_layers[0].active_render=True
