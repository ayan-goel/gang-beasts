"""Surface nets for the single, articulated candy shell. No runtime meshing dependencies."""
from itertools import product
from math import ceil, floor


def skin_surface(mesh, field, weights, step=.04):
    # Use a single shared vertex per crossed cell so normals and skinning stay
    # continuous where the head, shoulders and hips meet.
    corners = list(product(range(2), repeat=3))
    edges = [(a, b) for a in corners for b in corners
             if sum(abs(i-j) for i, j in zip(a, b)) == 1 and a < b]
    bounds = [(-.80,.80), (-.07,1.83), (-.50,.50)]
    grid = [range(floor(lo/step), ceil(hi/step)+1) for lo,hi in bounds]
    samples = {(i,j,k): field(i*step, j*step, k*step) for i,j,k in product(*grid)}
    cells = {}
    for i,j,k in product(*(axis[:-1] for axis in grid)):
        values = {c: samples[i+c[0], j+c[1], k+c[2]] for c in corners}
        if min(values.values()) >= 0 or max(values.values()) < 0:
            continue
        crossings = []
        for a,b in edges:
            va, vb = values[a], values[b]
            if (va < 0) != (vb < 0):
                t = va / (va-vb)
                crossings.append(tuple(a[n] + t*(b[n]-a[n]) for n in range(3)))
        point = tuple((base + sum(v[n] for v in crossings)/len(crossings))*step
                      for n, base in enumerate((i,j,k)))
        cells[i,j,k] = len(mesh.points)
        mesh.points.append((point, weights(*point)))

    for index in cells:
        for axis in range(3):
            end = list(index)
            end[axis] += 1
            inside = samples[index] < 0
            if inside == (samples[tuple(end)] < 0):
                continue
            ring = []
            for u,v in [(-1,-1),(0,-1),(0,0),(-1,0)]:
                other = list(index)
                other[(axis+1)%3] += u
                other[(axis+2)%3] += v
                ring.append(cells[tuple(other)])
            if not inside:
                ring.reverse()
            a,b,c,d = ring
            mesh.faces.extend([((a,b,c),0), ((a,c,d),0)])
