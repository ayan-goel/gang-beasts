"""Run blender -b -t 2 --python-exit-code 1 -P industrial.py -- OUT [STAGE ...]."""
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0,str(HERE))
from industrial_shapes import bpy, batches, finish

BUILDERS = {'metro-splice':'industrial_metro','kiln-line':'industrial_kiln',
            'crane-yard':'industrial_port','rolling-stock':'industrial_rail'}
out, *requested = sys.argv[sys.argv.index('--')+1:]
out = Path(out).resolve()
out.mkdir(exist_ok=True,parents=True)
catalog={m['id']:m for m in json.loads((ROOT/'assets/maps/tour.json').read_text())}

for name in requested or BUILDERS:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    batches.clear()
    solids=catalog[name]['objects']
    specs=__import__(BUILDERS[name]).build(solids)
    # The exported body number is the server ID used by snapshots, not a
    # modelling sequence number. Reject any missing solid before export.
    bodies={f"Body{obj['id']}" for obj in solids}
    if bodies != {b for b in batches if b.startswith('Body')}:
        raise ValueError(f'Unmatched body slot in {name}')
    finish()
    bpy.ops.export_scene.gltf(filepath=str(out/(name+'.glb')),export_format='GLB',
        export_animations=False,export_materials='NONE',export_vertex_color='ACTIVE')
    (out/(name+'.json')).write_text(json.dumps(specs,indent=2)+'\n')
