"""Build five tour scenes with Blender 4.2.

blender -b --python-exit-code 1 -P tools/blender/tour/spectacle.py -- /path/to/cache [stage-id ...]
node tools/blender/tour/spectacle.mjs /path/to/cache [stage-id ...]
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from spectacle_common import bpy, batches, finish, fill_shadows, json


def build(key, folder):
    from importlib import import_module
    bpy.ops.wm.read_factory_settings(use_empty=True)
    batches.clear()
    stage = import_module('spectacle_' + key.split('-')[0]).build()
    assert stage.key == key
    finish()
    fill_shadows()
    bpy.ops.export_scene.gltf(filepath=str(folder / (key+'.glb')), export_format='GLB',
        export_animations=False, export_materials='NONE', export_yup=True, export_vertex_color='ACTIVE')
    (folder / (key+'.json')).write_text(json.dumps(stage.info, indent=2)+'\n')
    if '--preview' in sys.argv:
        from spectacle_preview import render
        render(stage, folder)


if __name__ == '__main__':
    args = sys.argv[sys.argv.index('--')+1:]
    folder = Path(args[0]).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    keys = [arg for arg in args[1:] if arg != '--preview']
    for key in keys or ['cloud-courier','ice-radio','carnival-wheel','orbital-dock','drum-machine']:
        build(key, folder)
