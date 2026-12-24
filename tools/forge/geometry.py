"""Small geometry the stages share. Points are rows of x, y, z in metres: +x is the figure's left, +y up, +z ahead."""

import numpy as np

MIRROR = np.array([-1.0, 1.0, 1.0])


def smoothstep(low, high, x):
    """0 below `low`, 1 above `high`, and an even S between them."""
    t = np.clip((x - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def rotation(axis, degrees):
    """The matrix that turns by an angle about an axis."""
    angle = np.radians(degrees)
    c, s = np.cos(angle), np.sin(angle)
    x, y, z = np.array(axis, float) / np.linalg.norm(axis)
    k = 1 - c
    return np.array(
        [
            [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
            [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
            [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
        ]
    )


def turn_toward(start, goal, share=1.0, most=180):
    """The turn that brings one direction a share of the way to another, by no more than `most` degrees."""
    start = start / np.linalg.norm(start)
    goal = goal / np.linalg.norm(goal)
    axis = np.cross(start, goal)
    sine = np.linalg.norm(axis)
    if sine <= 1e-6:
        return np.eye(3)
    degrees = np.degrees(np.arctan2(sine, start @ goal))
    return rotation(axis / max(sine, 1e-9), min(degrees * share, most))


def fit_similarity(source, target):
    """Scale, rotation and shift that lay one set of points best on another (Kabsch)."""
    source_middle = source.mean(0)
    target_middle = target.mean(0)
    u, s, v = np.linalg.svd((source - source_middle).T @ (target - target_middle))
    sign = np.sign(np.linalg.det(v.T @ u.T))
    turn = v.T @ np.diag([1, 1, sign]) @ u.T
    scale = (s * [1, 1, sign]).sum() / ((source - source_middle) ** 2).sum()
    return scale, turn, target_middle - scale * turn @ source_middle


def normals(points, triangles):
    """Unit normals of the points, each triangle counting by its area."""
    corners = points[triangles]
    face = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    total = np.zeros_like(points)
    for corner in range(3):
        np.add.at(total, triangles[:, corner], face)
    return total / (np.linalg.norm(total, axis=1, keepdims=True) + 1e-12)


def ball(points):
    """The ball that passes nearest to all the points: its middle and its radius."""
    near = points.mean(0)
    local = points - near
    x = np.linalg.lstsq(np.c_[2 * local, np.ones(len(local))], (local**2).sum(1), rcond=None)[0]
    return x[:3] + near, float(np.sqrt(x[3] + x[:3] @ x[:3]))


def quad_edges(quads):
    """All four edges of every quad, in the quad's own direction."""
    return np.concatenate([quads[:, [k, (k + 1) % 4]] for k in range(4)])
