"""Writes the file the engine reads. The layout is described in the readme and read by src/human/template.rs."""

import numpy as np

import rig
from atlas import ISLANDS
from geometry import ball, normals

MAGIC = b"SYMH"
VERSION = 2

# Units of the stored whole numbers. The reader divides by the same.
POINTS_PER_METRE = 16000
MOST_TURN = 0.5  # radians in the shading's turns, stored as 127

# A point that no face slider moves by more than this (metres) is stored with the body, and face sliders skip it.
MOVED_BY_A_FACE = 2e-5

# Named places on the surface, by landmark.
MARKS = {
    "chin": 8, "nose_tip": 30, "nose_root": 27, "lip_top": 51, "lip_bottom": 57, "mouth_left": 54,
    "mouth_right": 48, "brow_left_in": 22, "brow_left_mid": 24, "brow_left_out": 26, "eye_left_in": 42,
    "eye_left_out": 45,
}  # fmt: skip


class Order:
    """The order of the points in the file: head before body, and in each the midline before the left side."""

    def __init__(self, figure, surface, directions):
        rest = figure.body.points
        mirror = figure.body.mirror
        used = np.unique(surface.triangles)
        used = np.unique(np.where(rest[used, 0] >= -1e-6, used, mirror[used]))
        reach = np.zeros(len(rest))
        for direction in directions:
            if direction.face_only:
                reach = np.maximum(reach, np.linalg.norm(direction.moves, axis=1))
        head = reach[used] > MOVED_BY_A_FACE
        middle = mirror[used] == used
        self.half = used[np.lexsort((used, ~middle, ~head))]
        self.counts = [int((a & b).sum()) for a in (head, ~head) for b in (middle, ~middle)]
        head_middle, head_left, body_middle, _ = self.counts
        self.head_count = head_middle + head_left
        # The reader makes the right side in this order, after the half.
        left = np.r_[head_middle : self.head_count, self.head_count + body_middle : len(self.half)]
        self.all = np.concatenate([self.half, mirror[self.half[left]]])
        self.place = np.full(len(rest), -1)
        self.place[self.all] = np.arange(len(self.all))


def corners_of(surface, order):
    """The distinct corners (point, u, v, island), and the triangles as indices into them."""
    known = {}
    points = order.place[surface.triangles]
    uvs = np.round(surface.uvs * 65535).astype(int)
    triangles = np.zeros_like(points)
    for index, island in enumerate(surface.islands):
        for k in range(3):
            corner = (int(points[index, k]), *uvs[index, k].tolist(), int(island))
            triangles[index, k] = known.setdefault(corner, len(known))
    return np.array(list(known)), triangles


def shading_turns(figure, skin_triangles):
    """What the fine scan's surface turns by against the reduced one's, as an axis times the sine of the angle."""
    body = figure.body
    fine = body.triangles[body.is_skin[body.triangles].all(1)]
    coarse = np.concatenate([skin_triangles, body.mirror[skin_triangles][:, ::-1]])
    turn = np.cross(normals(figure.points, coarse), normals(figure.points, fine))
    turn[~body.is_skin] = 0
    length = np.linalg.norm(turn, axis=1, keepdims=True)
    return turn * np.minimum(1, MOST_TURN / np.maximum(length, 1e-9))


def hold(figure, order, weights):
    """Four joints and their shares for each point of the half."""
    joints, shares = rig.heaviest_four(weights[order.half])
    # Teeth and tongue are rigid: the lower ones go with the jaw, everything else inside with the head.
    lower = (figure.lower_teeth | figure.tongue)[order.half]
    inside = ~figure.body.is_skin[order.half]
    joints[inside] = rig.HEAD
    joints[inside & lower, 0] = rig.JAW
    shares[inside] = [255, 0, 0, 0]
    return np.stack([joints, shares], -1)


def marks(figure, order):
    """The nearest drawn point to each named place."""
    points = figure.points[order.all]
    skin = figure.body.is_skin[order.all]

    def nearest(place):
        return int(np.argmin(np.linalg.norm(points - place, axis=1) + 1e9 * ~skin))

    found = {name: nearest(figure.rig.landmark(figure.points, index)) for name, index in MARKS.items()}
    found["crown"] = nearest(points[skin][np.argmax(points[skin][:, 1])])
    ear = figure.points[figure.rig.left_ear]
    found["ear_left_top"] = nearest(ear[np.argmax(ear[:, 1])])
    found["ear_left_low"] = nearest(ear[np.argmin(ear[:, 1])])
    return found


def paint_guide(figure):
    """Where the painter finds a point: the scan's own resting place, and shares of head, ear, lip and inside."""
    gnm = figure.gnm
    group = gnm.head.groups
    places = gnm.body.points.copy()
    places[gnm.on_body] = gnm.head.points
    shares = np.zeros((len(places), 4))
    shares[gnm.on_body, 0] = 1
    shares[gnm.on_body, 1] = np.clip(group["ears"], 0, 1)
    shares[gnm.on_body, 2] = np.clip(np.maximum(group["upper_lip"], group["lower_lip"]), 0, 1)
    shares[~gnm.body.is_skin, 3] = 1
    return places, shares


class File:
    def __init__(self):
        self.data = bytearray()

    def add(self, values, kind):
        self.data += np.asarray(values).astype(kind).tobytes()

    def name(self, text):
        self.add(len(text), "u1")
        self.data += text.encode()


def human_file(figure, surface, skin_triangles, directions):
    """The bytes of human.bin. The order of the calls below is the format."""
    # The two front teeth meet on the midline, so that the mirror image leaves no gap.
    figure.points[surface.front_teeth, 0] = 0
    for direction in directions:
        direction.moves[surface.front_teeth, 0] = 0

    order = Order(figure, surface, directions)
    half = order.half
    corners, triangles = corners_of(surface, order)
    named = marks(figure, order)
    left_eye, _ = figure.rig.eyes

    def globe(points):
        return ball(points[left_eye])[1]

    file = File()
    file.data += MAGIC
    counts = [len(corners), len(triangles), rig.JOINTS, len(directions), len(ISLANDS), len(named)]
    file.add([VERSION, *order.counts, *counts], "<u4")
    radius = np.mean([ball(figure.points[eye])[1] for eye in figure.rig.eyes])
    weights, swing = figure.rig.weights()
    file.add([radius, 0, *swing], "<f4")  # the 0 is a field the reader skips

    file.add(np.round(figure.points[half] * POINTS_PER_METRE), "<i2")
    file.add(hold(figure, order, weights), "u1")
    file.add(np.round(shading_turns(figure, skin_triangles)[half] / MOST_TURN * 127), "i1")
    places, shares = paint_guide(figure)
    file.add(np.round(places[half] * POINTS_PER_METRE), "<i2")
    file.add(np.round(shares[half] * 255), "u1")

    file.add(corners[:, 0], "<u2")
    file.add(corners[:, 1:3], "<u2")
    file.add(corners[:, 3], "u1")
    file.add(triangles, "<u2")
    file.add(surface.middles, "<f4")
    file.add(figure.joints, "<f4")
    for name in ISLANDS:
        file.name(name)
    for name, point in named.items():
        file.name(name)
        file.add(point, "<u2")

    for direction in directions:
        moves = direction.moves[half[: order.head_count] if direction.face_only else half]
        # Every direction has its own unit, so its largest move uses the whole byte.
        step = float(np.abs(moves).max()) / 127
        joint_step = max(float(np.abs(direction.joints).max()) / 32767, 1e-9)
        growth = globe(figure.points + direction.moves * 0.5) - globe(figure.points - direction.moves * 0.5)
        file.name(direction.name)
        file.add(direction.face_only, "u1")
        file.add([step, joint_step, growth], "<f4")
        file.add(np.round(direction.joints / joint_step), "<i2")
        file.add(np.round(moves / step), "i1")
    return bytes(file.data)
