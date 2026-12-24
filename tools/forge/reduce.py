"""Makes the scan's skin light enough for a game: 31,748 quads down to 14,000 triangles.

One half of the skin is reduced and the other half is its mirror image. Points are never moved or invented, only
dropped: a point is merged into a neighbour along an edge, cheapest first, by the usual sum of squared distances
to the planes it stood on (Garland and Heckbert's quadrics). The cost is watched on several figures and poses at
once, so a point that only matters in an open mouth or a bent elbow is kept as well.
"""

import heapq

import numpy as np

from figure import finger_bends, pose
from geometry import rotation

HALF_TRIANGLES = 7000

# A merge must not turn a triangle by more than about 75 degrees on any watched figure (cosine 0.25 and up), nor
# leave a sliver whose doubled area is below this share of its longest edge squared.
LEAST_COSINE = 0.25
LEAST_AREA = 0.12

# What the edge between lips and mouth counts in `importance`.
LIPS_EDGE = 70


def bent_figure(body, points, joints):
    """Arms, legs and fingers bent, so that elbows, knees and knuckles keep enough points."""
    turns = {}
    for side, sign in (("left", 1), ("right", -1)):
        turns[side + "_arm"] = rotation([0, 0, 1], -sign * 30)
        turns[side + "_elbow"] = rotation([1, 0, 0], -80)
        turns[side + "_leg"] = rotation([1, 0, 0], -70)
        turns[side + "_knee"] = rotation([1, 0, 0], 85)
        turns[side + "_foot"] = rotation([1, 0, 0], 15)
    # Minus: the fingers bend backward here. That is how the shipped mesh was made, see "Known oddities" in the
    # readme.
    turns.update(finger_bends(body, joints, lambda finger, knuckle: -55))
    return pose(body, points, joints, turns)[0]


def watched_figures(gnm, bodies):
    """The figures a merge is judged on, and how much each counts."""
    woman, joints = bodies.shaped(bodies.woman)
    man, _ = bodies.shaped(bodies.man)
    heavy = bodies.none.copy()
    heavy[bodies.shape[:2]] = (2.2, 0.6)
    thin = bodies.none.copy()
    thin[bodies.shape[:2]] = (-1.8, -0.6)
    expression = gnm.expressions
    shouting = expression(jaw_drop=0.8, eyes_closed_l=1, eyes_closed_r=1)
    laughing = expression(
        lip_corner_puller_l=1, lip_corner_puller_r=1, cheek_raiser_l=0.8, cheek_raiser_r=0.8,
        inner_brow_raiser_l=0.7, inner_brow_raiser_r=0.7,
    )  # fmt: skip
    kissing = expression(lip_pucker_l=1, lip_pucker_r=1, brow_lowerer_l=1, brow_lowerer_r=1)
    watched = [
        (woman, 1.0),
        (man, 1.0),
        (bodies.shaped(heavy)[0], 0.5),
        (bodies.shaped(thin)[0], 0.5),
        (bent_figure(gnm.body, woman, joints), 1.2),
        (woman + shouting, 1.0),
        (man + laughing, 1.0),
        (woman + kissing, 0.7),
    ]
    return np.stack([points for points, _ in watched]), np.array([weight for _, weight in watched])


def importance(gnm):
    """How dear each point is. The numbers were raised by eye where a reduced figure looked poor."""
    body = gnm.body
    head = gnm.head
    rest = body.points
    _, y, z = head.points.T
    group = head.groups
    on_head = body.groups["head"] > 0.5
    dear = np.full(len(rest), 1.0)

    def at_least(where, value):
        dear[where] = np.maximum(dear[where], value)

    dear[on_head] = 2.6
    dear[body.held_by(*[name for name in body.joint_names if "_hand" in name]) > 0.5] = 2.2
    dear[on_head & (rest[:, 2] > 0.085)] = 8  # the front of the face
    for value, names in (
        (30, ("upper_lip", "lower_lip")),
        (14, ("left_orbital_region", "right_orbital_region")),
        (14, ("nose_region",)),
    ):
        weight = np.maximum.reduce([group[name] for name in names])
        dear[:] = np.maximum(dear, value * gnm.spread(weight.astype(float)))
    dear[gnm.head_group("ears")] = 3.2
    at_least(gnm.on_body[head.eye_rims()], 60)
    # Under hair, inside mouth and sockets, and under the soles nobody looks.
    scalp = (z < 0.04) & (y > 0.30) & (group["ears"] < 0.3) & (group["skin_exterior"] > 0.5)
    dear[gnm.spread(scalp)] = 0.7
    hidden = gnm.head_group("mouth_sock") | gnm.head_group("eye_sockets")
    dear[hidden & (dear < 30)] = 0.5
    dear[rest[:, 1] < 0.085] = 0.45

    # The edge where the lips turn into the mouth: without it an open mouth has a ragged rim.
    in_mouth = gnm.head_group("mouth_sock")
    lips = gnm.spread((group["upper_lip"] + group["lower_lip"]) > 0.5)
    quads = body.quads
    dear[np.unique(quads[in_mouth[quads].any(1) & lips[quads].any(1)])] = LIPS_EDGE
    for corner in (48, 54, 60, 64):
        middle = head.points[gnm.landmark_points[corner]].mean(0)
        nearest = gnm.on_body[np.argmin(((head.points - middle) ** 2).sum(1))]
        near = np.linalg.norm(rest - rest[nearest], axis=1) < 0.012
        at_least(near & on_head & (rest[:, 2] > 0.05), 60)
    under_nose = head.points[gnm.landmark_points[33]].mean(0)[1] + 0.012
    dear[gnm.on_body[(group["nose_region"] > 0.5) & (y < under_nose)]] = 26
    return dear


class HalfSkin:
    """The left half of the skin while it is being reduced."""

    def __init__(self, gnm, bodies):
        self.figures, self.weights = watched_figures(gnm, bodies)
        self.dear = importance(gnm)
        self.with_one = np.concatenate([self.figures, np.ones((*self.figures.shape[:2], 1))], 2)
        self.split_quads(gnm.body)
        self.triangles_at = {}
        for index, triangle in enumerate(self.triangles):
            for point in triangle:
                self.triangles_at.setdefault(int(point), set()).add(index)
        self.alive = np.ones(len(self.triangles), bool)
        self.version = np.zeros(gnm.body.points.shape[0], int)
        self.heap = []
        self.sum_planes()

    def split_quads(self, body):
        """Cuts each quad of the left half along its shorter diagonal."""
        middle = body.mirror == np.arange(len(body.points))
        left = body.is_skin & ((body.points[:, 0] >= -1e-6) | middle)
        shape = self.figures[0]
        triangles = []
        uvs = []
        for index in np.nonzero(left[body.quads].all(1))[0]:
            a, b, c, d = shape[body.quads[index]]
            if np.linalg.norm(a - c) <= np.linalg.norm(b - d):
                cuts = ((0, 1, 2), (0, 2, 3))
            else:
                cuts = ((0, 1, 3), (1, 2, 3))
            for cut in cuts:
                triangles.append(body.quads[index][list(cut)])
                uvs.append(body.quad_uvs[index][list(cut)])
        self.triangles = np.array(triangles, dtype=int)
        self.uvs = np.array(uvs)

    def plane(self, triangle):
        """The triangle's plane on every watched figure, and its area there."""
        a, b, c = (self.figures[:, point] for point in triangle)
        normal = np.cross(b - a, c - a)
        length = np.linalg.norm(normal, axis=1, keepdims=True) + 1e-15
        normal = normal / length
        return np.c_[normal, -(normal * a).sum(1)], length[:, 0] * 0.5

    def sum_planes(self):
        """Each point's quadric, and the lines that must keep their course: the midline and the texture's seams."""
        figures, weights = self.figures, self.weights
        planes = np.zeros((figures.shape[1], len(weights), 4, 4))
        edges = {}
        for index, triangle in enumerate(self.triangles):
            plane, area = self.plane(triangle)
            quadric = np.einsum("k,ki,kj->kij", area * weights, plane, plane)
            for corner in range(3):
                planes[triangle[corner]] += quadric
                a, b = triangle[corner], triangle[(corner + 1) % 3]
                edges.setdefault((min(a, b), max(a, b)), []).append(index)

        # For each point on such a line, its neighbours along it.
        self.line = {}
        for (a, b), sides in edges.items():
            border = len(sides) == 1
            if not border and not self.is_seam(a, b, sides):
                continue
            self.line.setdefault(a, set()).add(b)
            self.line.setdefault(b, set()).add(a)
            for index in sides:
                # A plane standing on the edge makes leaving the line expensive.
                plane, _ = self.plane(self.triangles[index])
                along = figures[:, b] - figures[:, a]
                length = np.linalg.norm(along, axis=1, keepdims=True) + 1e-12
                normal = np.cross(plane[:, :3], along / length)
                wall = np.c_[normal, -(normal * figures[:, a]).sum(1)]
                strength = length[:, 0] ** 2 * weights * (1.2 if border else 0.5)
                quadric = np.einsum("k,ki,kj->kij", strength, wall, wall)
                planes[a] += quadric
                planes[b] += quadric
        self.fixed = {point for point, others in self.line.items() if len(others) != 2}  # ends and forks
        self.quadrics = planes * self.dear[:, None, None, None]

    def is_seam(self, a, b, sides):
        """Whether the two triangles at an edge lie apart in the texture."""

        def uv(index, point):
            return self.uvs[index][self.triangles[index].tolist().index(point)]

        first, second = sides
        return any(np.abs(uv(first, point) - uv(second, point)).max() > 1e-5 for point in (a, b))

    def neighbours(self, point):
        return {int(other) for index in self.triangles_at[point] for other in self.triangles[index]} - {point}

    def offer(self, point, into):
        """Puts the merge of a point into a neighbour on the heap, if it is allowed at all."""
        if point in self.fixed:
            return
        if point in self.line and into not in self.line[point]:
            return
        place = self.with_one[:, into]
        cost = np.einsum("ki,kij,kj->", place, self.quadrics[point], place)
        # On flat skin all merges are free; there the short edges go first, and those into quiet points.
        length = ((self.figures[:, point] - self.figures[:, into]) ** 2).sum(1) @ self.weights
        dear = self.dear[point]
        cost = cost + 1e-9 * length * dear * 0.02 + length * 2e-7 * dear * len(self.triangles_at[into]) * 0.02
        heapq.heappush(self.heap, (cost, point, into, self.version[point], self.version[into]))

    def spoils(self, triangle, point, into):
        """Whether moving one corner folds a triangle over or makes a sliver of it."""
        moved = [into if corner == point else corner for corner in triangle]
        figures = self.figures

        def doubled_area(t):
            return np.cross(figures[:, t[1]] - figures[:, t[0]], figures[:, t[2]] - figures[:, t[0]])

        before = doubled_area(triangle)
        after = doubled_area(moved)
        size = np.linalg.norm(after, axis=1)
        if ((before * after).sum(1) < LEAST_COSINE * np.linalg.norm(before, axis=1) * size).any():
            return True
        corners = figures[0][moved]
        longest = max(((corners[k] - corners[(k + 1) % 3]) ** 2).sum() for k in range(3))
        return size[0] < LEAST_AREA * longest

    def merge(self, point, into):
        """Merges a point into a neighbour if the skin stays whole. Gives the number of triangles that went."""
        around = self.triangles_at[point]
        gone = [index for index in around if into in self.triangles[index]]
        if not gone:
            return 0
        kept = [index for index in around if index not in gone]
        opposite = {int(p) for index in gone for p in self.triangles[index]} - {point, into}
        if self.neighbours(point) & self.neighbours(into) != opposite:
            return 0
        if any(self.spoils(self.triangles[index], point, into) for index in kept):
            return 0

        # On a seam a point has one texture place on each side; a corner takes the new place of its own side.
        places = []
        for index in gone:
            corners = self.triangles[index].tolist()
            uvs = self.uvs[index]
            places.append((uvs[corners.index(point)].copy(), uvs[corners.index(into)].copy()))
        for index in kept:
            corner = self.triangles[index].tolist().index(point)
            old = self.uvs[index][corner]
            _, new = min(places, key=lambda place: np.abs(place[0] - old).max())
            self.uvs[index][corner] = new
            self.triangles[index][corner] = into
            self.triangles_at[into].add(index)
        for index in gone:
            self.alive[index] = False
            for corner in self.triangles[index]:
                self.triangles_at[int(corner)].discard(index)
        del self.triangles_at[point]
        self.quadrics[into] += self.quadrics[point]
        self.shorten_line(point, into)
        self.refresh(into)
        return len(gone)

    def shorten_line(self, point, into):
        if point not in self.line:
            return
        self.line[into].discard(point)
        for other in self.line[point] - {into}:
            self.line[other].discard(point)
            self.line[other].add(into)
            self.line[into].add(other)
        del self.line[point]

    def refresh(self, point):
        """New offers for everything round a point whose surroundings changed; the old ones go out of date."""
        touched = self.neighbours(point) | {point}
        self.version[point] += 1
        for other in touched:
            self.version[other] += 1
        for other in touched:
            for into in self.neighbours(other):
                self.offer(other, into)
        for other in {far for near in touched for far in self.neighbours(near)} - touched:
            for into in self.neighbours(other) & touched:
                self.offer(other, into)

    def reduce(self, target):
        for point in list(self.triangles_at):
            for into in self.neighbours(point):
                self.offer(point, into)
        left = int(self.alive.sum())
        while left > target and self.heap:
            _, point, into, version, into_version = heapq.heappop(self.heap)
            if point not in self.triangles_at or into not in self.triangles_at:
                continue
            if self.version[point] != version or self.version[into] != into_version:
                continue
            left -= self.merge(point, into)
        return self.triangles[self.alive], self.uvs[self.alive]


def reduced_half(gnm, bodies):
    """The left half's triangles, as points of the body model, and the texture places of their corners."""
    return HalfSkin(gnm, bodies).reduce(HALF_TRIANGLES)
