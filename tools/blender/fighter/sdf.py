"""Signed distance helpers and a surface-nets polygoniser (numpy only).

The body is authored as an implicit surface because smooth-min blends give the
soft, filleted shoulder and hip joins of a gummy toy, which joined primitives or a
plain voxel union cannot.
"""
import numpy as np


def smin(a, b, k):
    # Polynomial smooth minimum: blends within distance k and equals min() beyond it,
    # so a blend radius never leaks into parts that are further apart than k.
    h = np.clip(k - np.abs(a - b), 0, None) / k
    return np.minimum(a, b) - h * h * k * .25


def round_cone(p, a, b, r1, r2):
    """Distance to a capsule whose radius tapers from r1 at a to r2 at b (Quilez)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ba = b - a
    l2 = ba @ ba
    rr = r1 - r2
    a2 = l2 - rr * rr
    il2 = 1 / l2
    pa = p - a
    y = pa @ ba
    z = y - l2
    q = pa * l2 - y[..., None] * ba
    x2 = np.einsum('...i,...i', q, q)
    y2 = y * y * l2
    z2 = z * z * l2
    k = np.sign(rr) * rr * rr * x2
    top = np.sqrt(x2 + z2) * il2 - r2
    bottom = np.sqrt(x2 + y2) * il2 - r1
    side = (np.sqrt(np.maximum(x2 * a2 * il2, 0)) + y * rr) * il2 - r1
    return np.where(np.sign(z) * a2 * z2 > k, top, np.where(np.sign(y) * a2 * y2 < k, bottom, side))


def ellipsoid(p, c, r):
    # Quilez's bound: exact on the surface and close nearby, which is all projection needs.
    r = np.asarray(r, float)
    q = p - np.asarray(c, float)
    k0 = np.linalg.norm(q / r, axis=-1)
    k1 = np.linalg.norm(q / (r * r), axis=-1)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-9)


def rotate_z(p, pivot, angle):
    """Rotate points about the Z axis through pivot (used to pose arms for modelling)."""
    c, s = np.cos(angle), np.sin(angle)
    q = p - pivot
    out = q.copy()
    out[..., 0] = c * q[..., 0] - s * q[..., 1]
    out[..., 1] = s * q[..., 0] + c * q[..., 1]
    return out + pivot


def gradient(field, p, eps=1e-4):
    g = np.empty_like(p)
    for axis in range(3):
        d = np.zeros(3)
        d[axis] = eps
        g[:, axis] = (field(p + d) - field(p - d)) / (2 * eps)
    return g


def project(field, p, steps=4):
    """Newton-project points onto the zero set so remeshed vertices sit on the exact surface."""
    for _ in range(steps):
        g = gradient(field, p)
        p = p - (field(p) / np.maximum((g * g).sum(1), 1e-12))[:, None] * g
    return p


def surface_nets(field, lo, hi, h):
    """Polygonise field < 0 into a quad mesh (naive surface nets).

    Quads are emitted unoriented; the caller recalculates normals. Surface nets is
    chosen over marching cubes for its clean quad-dominant output, which remeshes well.
    """
    axes = [np.arange(lo[i], hi[i] + h, h) for i in range(3)]
    grid = np.stack(np.meshgrid(*axes, indexing='ij'), -1)
    f = field(grid.reshape(-1, 3)).reshape(grid.shape[:3]).astype(np.float32)
    nx, ny, nz = f.shape
    corners = [(i, j, k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    cv = {c: f[c[0]:nx - 1 + c[0], c[1]:ny - 1 + c[1], c[2]:nz - 1 + c[2]] for c in corners}
    edges = [(a, b) for a in corners for b in corners if a < b and sum(abs(x - y) for x, y in zip(a, b)) == 1]
    total = np.zeros(cv[corners[0]].shape + (3,), np.float32)
    count = np.zeros(cv[corners[0]].shape, np.int32)
    for a, b in edges:
        fa, fb = cv[a], cv[b]
        cross = (fa < 0) != (fb < 0)
        t = np.where(cross, fa / np.where(cross, fa - fb, 1), 0)
        for axis in range(3):
            total[..., axis] += np.where(cross, a[axis] + t * (b[axis] - a[axis]), 0)
        count += cross
    active = count > 0
    index = -np.ones(active.shape, np.int64)
    index[active] = np.arange(active.sum())
    cells = np.argwhere(active)
    verts = (cells + total[active] / count[active][:, None]) * h + np.asarray(lo)
    inside = f < 0
    quads = []
    # A sign change on a grid edge is shared by the four cells around that edge.
    for axis in range(3):
        u, v = [a for a in range(3) if a != axis]
        sl = [slice(None)] * 3
        sl[axis] = slice(0, -1)
        nxt = [slice(None)] * 3
        nxt[axis] = slice(1, None)
        change = inside[tuple(sl)] != inside[tuple(nxt)]
        for e in np.argwhere(change):
            if e[u] == 0 or e[v] == 0 or e[u] >= f.shape[u] - 1 or e[v] >= f.shape[v] - 1:
                continue
            ring = []
            for du, dv in ((-1, -1), (0, -1), (0, 0), (-1, 0)):
                c = e.copy()
                c[u] += du
                c[v] += dv
                ring.append(index[tuple(c)])
            quads.append(ring)
    return verts, np.asarray(quads, np.int64)
