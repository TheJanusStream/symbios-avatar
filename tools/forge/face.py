"""Faces: the two average faces, the changes of measures the sliders ask for, and the drawn style laid over them."""

from dataclasses import dataclass, replace

import numpy as np

from geometry import normals, quad_edges

# What is measured on a face: from which landmark to which, along which axis (0 across, 1 up, 2 ahead), with which
# sign. Landmarks 0 to 67 are the usual 68 (jaw line, brows, nose, eyes, mouth); 68 to 72 are our own, see below.
MEASURES = {
    "cheek": (1, 15, 0, -1),
    "jaw": (4, 12, 0, -1),
    "gonion": (5, 11, 0, -1),
    "chin": (7, 9, 0, -1),
    "nose_w": (31, 35, 0, -1),
    "nose_l": (27, 33, 1, 1),
    "mouth": (48, 54, 0, -1),
    "uplip": (51, 62, 1, 1),
    "lolip": (66, 57, 1, 1),
    "eye_h": (37, 41, 1, 1),
    "eye_w": (36, 39, 0, -1),
    "gap": (39, 42, 0, -1),
    "brow": (19, 37, 1, 1),
    "lower": (33, 8, 1, 1),
    "nose_out": (30, 33, 2, 1),
    "chin_out": (8, 33, 2, 1),
    "brow_out": (19, 37, 2, 1),
    "neck": (68, 69, 0, 1),
    "hollow_l": (71, 30, 2, 1),
    "hollow_r": (72, 30, 2, 1),
    "throat": (70, 8, 1, 1),
    "throat_z": (70, 8, 2, 1),
    "lip_out": (57, 8, 2, 1),
    "ulip_out": (51, 33, 2, 1),
}
# These say how far something stands out. Their size on a face means nothing, so they are asked for in metres; all
# others are asked for as a share of their size.
IN_METRES = {
    "lip_out", "ulip_out", "nose_out", "chin_out", "brow_out", "hollow_l", "hollow_r", "throat", "throat_z",
}  # fmt: skip

# How the two leading faces differ from GNM's average woman and man. Chosen by eye.
WOMAN = {
    "cheek": -0.01, "jaw": -0.07, "gonion": -0.09, "chin": -0.10, "nose_w": -0.09, "nose_l": -0.02, "mouth": 0.01,
    "uplip": 0.10, "lolip": 0.08, "eye_h": 0.14, "eye_w": 0.05, "brow": 0.05, "lower": -0.03, "nose_out": 0.0,
    "chin_out": 0.0015, "neck": -0.05, "hollow_l": -0.0015, "hollow_r": -0.0015, "throat": 0.003,
}  # fmt: skip
MAN = {
    "cheek": -0.05, "jaw": -0.115, "gonion": -0.055, "chin": -0.03, "nose_w": -0.11, "nose_l": 0.02, "mouth": -0.13,
    "uplip": 0.10, "lolip": -0.22, "eye_h": 0.16, "eye_w": 0.06, "brow": -0.04, "lower": 0.0, "nose_out": 0.001,
    "chin_out": 0.0065, "brow_out": 0.0022, "neck": -0.13, "hollow_l": -0.0065, "hollow_r": -0.0065,
    "throat": 0.008, "throat_z": -0.008, "lip_out": -0.0028, "ulip_out": -0.0012,
}  # fmt: skip

# A slider that asks for one measure holds these still, less firmly than what it asks for.
HELD_STILL = (
    "cheek", "jaw", "gonion", "chin", "nose_w", "nose_l", "mouth", "uplip", "lolip", "eye_h", "eye_w", "gap",
    "brow", "lower", "nose_out", "chin_out", "neck",
)  # fmt: skip
HOLD = 0.35

# The identity directions of skin and skull; the rest are teeth and eyes, which no landmark sees.
USED_DIRECTIONS = 170
# The pull toward the average face, as in body.py.
CAUTION = 0.35


@dataclass(frozen=True)
class Style:
    """How the drawn style reshapes a scanned face at full strength. Lengths in metres, the rest shares."""

    eye: tuple  # eyes and globes larger: across, up
    jaw: float  # lower face narrower toward the chin
    jaw_evenly: float  # 1 narrows the whole jaw line alike, less spares it near the ears
    chin: float  # chin raised
    chin_ahead: float
    cheek: float  # cheekbones out
    brow_up: float
    brow_ahead: float
    nose: float  # narrower
    nose_up: float  # shorter, from below
    nose_back: float
    mouth: float  # wider
    mouth_ahead: float
    lip: float  # fuller lips
    smile: float  # corners raised
    neck: tuple  # slimmer: across, deep
    smoothing: tuple  # evening out under the eyes: at no style, and what full style adds


# What was chosen: each sex's own style, used at STRENGTH (figure.py).
CHOSEN = (
    Style(
        eye=(0.30, 0.42), jaw=0.20, jaw_evenly=1.0, chin=0.004, chin_ahead=0.0010, cheek=0.0022,
        brow_up=0.0030, brow_ahead=-0.0006, nose=0.17, nose_up=0.0045, nose_back=0.0022,
        mouth=-0.04, mouth_ahead=0.0010, lip=0.22, smile=0.0008, neck=(0.14, 0.10), smoothing=(0.55, 0.35),
    ),
    Style(
        eye=(0.22, 0.28), jaw=0.13, jaw_evenly=0.4, chin=0.0, chin_ahead=0.0040, cheek=0.0016,
        brow_up=0.0, brow_ahead=0.0012, nose=0.07, nose_up=0.001, nose_back=0.0002,
        mouth=-0.07, mouth_ahead=0.0, lip=-0.06, smile=0.0022, neck=(0.05, 0.03), smoothing=(0.72, 0.26),
    ),
)  # fmt: skip
# The far end of the "style" slider: clearly drawn faces.
DRAWN = (
    replace(
        CHOSEN[0], eye=(0.34, 0.46), lip=0.02, jaw=0.13, chin=0.003, nose=0.24, nose_up=0.0055, mouth=-0.11,
        smile=0.0030, cheek=0.0022, brow_up=0.0036, chin_ahead=0.0004,
    ),
    replace(
        CHOSEN[1], eye=(0.27, 0.36), lip=-0.10, jaw=0.05, chin=0.002, nose=0.10, nose_up=0.0032, mouth=-0.10,
        smile=0.0034, cheek=0.0014, brow_up=0.0010, chin_ahead=0.0010,
    ),
)  # fmt: skip


def spread_out(points, count):
    """Picks points as far from each other as they go."""
    chosen = [0]
    distance = np.linalg.norm(points - points[0], axis=1)
    for _ in range(count - 1):
        farthest = int(distance.argmax())
        chosen.append(farthest)
        distance = np.minimum(distance, np.linalg.norm(points - points[farthest], axis=1))
    return np.array(chosen)


def warp(points, source, target):
    """Moves points along with a few that are told where to go, smoothly in between (radial basis functions)."""
    count = len(source)
    distance = np.linalg.norm(source[:, None] - source[None], axis=2)
    affine = np.c_[np.ones(count), source]
    # The small diagonal lets the warp miss its goals by a little rather than fold between two near ones.
    system = np.block([[distance + np.eye(count) * 1e-5, affine], [affine.T, np.zeros((4, 4))]])
    weights = np.linalg.solve(system, np.r_[target - source, np.zeros((4, 3))])
    move = np.zeros_like(points)
    for start in range(0, len(points), 4000):
        part = points[start : start + 4000]
        reach = np.linalg.norm(part[:, None] - source[None], axis=2)
        move[start : start + 4000] = reach @ weights[:count] + np.c_[np.ones(len(part)), part] @ weights[count:]
    return points + move


class Faces:
    def __init__(self, gnm):
        self.gnm = gnm
        self.head = head = gnm.head
        x, y, z = head.points.T
        self.eyes = [head.groups[f"{side}_eye"] > 0.5 for side in ("left", "right")]
        self.corneas = [eye & (head.groups["eye_exteriors"] > 0.5) for eye in self.eyes]
        rims = head.eye_rims()
        self.lids = [rims[x[rims] > 0], rims[x[rims] < 0]]
        # What the style leaves alone: the back of the skull, its top, the neck. A sample of 70 points holds them.
        still = np.nonzero(head.is_skin & ((z < 0.035) | (y > 0.355) | (y < 0.15)))[0]
        self.still = still[spread_out(head.points[still], 70)]

        edges = quad_edges(head.quads)
        self.skin_edges = edges[head.is_skin[edges].all(1)]
        self.neighbours = np.bincount(self.skin_edges.ravel(), minlength=len(head.points)).clip(1)[:, None]
        self.triangles = np.concatenate([head.quads[:, [0, 1, 2]], head.quads[:, [0, 2, 3]]])

        # Five more places past the 68: both sides of the neck, under the chin, and the hollow of each cheek.
        self.own_marks = [
            self.neck_side(1),
            self.neck_side(-1),
            self.front_point(0, 0.196, 0.0),
            self.front_point(0.048, 0.262, 0.03),
            self.front_point(-0.048, 0.262, 0.03),
        ]
        self.effect = self.measure(self.marks(head.identity[:USED_DIRECTIONS]))
        self.average = [self.leading(sex, wants) for sex, wants in enumerate((WOMAN, MAN))]
        self.expression = self.resting_smile()

    # --- places and measures

    def near_level(self, height, ahead_of):
        points = self.head.points
        level = np.abs(points[:, 1] - height) < 0.004
        return self.head.is_skin & level & (points[:, 2] > ahead_of) & (self.head.groups["ears"] < 0.2)

    def neck_side(self, sign, height=0.185):
        x = self.head.points[:, 0]
        places = np.nonzero(self.near_level(height, -9) & (x * sign >= -1e-4))[0]
        return places[np.argmax(np.abs(x[places]))]

    def front_point(self, across, height, ahead_of):
        points = self.head.points
        places = np.nonzero(self.near_level(height, ahead_of) & (points[:, 0] * np.sign(across or 1) >= -1e-4))[0]
        return places[np.argmin(np.abs(points[places, 0] - across) * 4 - points[places, 2])]

    def landmarks(self, points):
        """The 68 landmarks, of one head or of a stack of directions."""
        return (points[..., self.gnm.landmark_points, :] * self.gnm.landmark_shares[..., None]).sum(-2)

    def marks(self, points):
        """The 68 landmarks and our own five."""
        return np.concatenate([self.landmarks(points), points[..., self.own_marks, :]], -2)

    @staticmethod
    def measure(marks):
        return {
            name: (marks[..., a, axis] - marks[..., b, axis]) * sign for name, (a, b, axis, sign) in MEASURES.items()
        }

    # --- identities and the expression

    def leading(self, sex, wants):
        """GNM's average face of a sex, moved to the measures we want of it."""
        identity = self.gnm.decoder.average(sex).astype(float)
        plain = self.head.points + np.tensordot(identity, self.head.identity, 1)
        size = self.measure(self.marks(plain))
        effect = np.stack([self.effect[name] for name in wants], 1).T * 1e3
        change = [want * 1e3 if name in IN_METRES else size[name] * 1e3 * want for name, want in wants.items()]
        pull = CAUTION * np.eye(USED_DIRECTIONS)
        identity[:USED_DIRECTIONS] += np.linalg.solve(effect.T @ effect + pull, effect.T @ np.array(change))
        return identity

    def changed(self, **wants):
        """The most ordinary change of a face that alters the asked measures and holds the others."""
        middle = (self.average[0] + self.average[1]) / 2
        plain = self.head.points + np.tensordot(middle, self.head.identity, 1)
        size = self.measure(self.marks(plain))
        asked = dict.fromkeys(HELD_STILL, 0.0)
        asked.update(wants)
        weight = np.array([1.0 if name in wants else HOLD for name in asked])
        effect = np.stack([self.effect[name] for name in asked], 1).T * 1e3
        change = np.array(
            [want * 1e3 * (1 if name in IN_METRES else size[name]) for name, want in asked.items()]
        )
        effect = effect * weight[:, None]
        change = change * weight
        identity = np.zeros(len(middle))
        pull = CAUTION * np.eye(USED_DIRECTIONS)
        identity[:USED_DIRECTIONS] = np.linalg.solve(effect.T @ effect + pull, effect.T @ change)
        return identity

    def resting_smile(self, up=0.0032, out=0.0022):
        """The expression at rest: mouth corners a little up and out, lips a touch closer, chin and nose still.
        """
        names = self.head.expression_names
        lower_face = [i for i, name in enumerate(names) if "lower_face" in name][:90]
        moves = self.landmarks(self.head.expression[lower_face])
        rows = []
        wanted = []
        for corner, sign in ((48, -1), (54, 1)):
            rows += [moves[:, corner, 0] * sign, moves[:, corner, 1]]
            wanted += [out, up]
        for upper, lower in ((61, 67), (62, 66), (63, 65)):
            rows.append((moves[:, upper, 1] - moves[:, lower, 1]) * 3)
            wanted.append(-0.0018)
        for still in (8, 30):
            rows.append(moves[:, still, 1])
            wanted.append(0.0)
        effect = np.array([row * 1e3 for row in rows])
        change = np.array([value * 1e3 for value in wanted])
        pull = 0.35 * np.eye(len(lower_face))
        expression = np.zeros(len(names))
        expression[lower_face] = np.linalg.solve(effect.T @ effect + pull, effect.T @ change)
        # One more of the model's expression numbers sets the size of the pupils.
        expression[names.index("pupils_000")] = -1.6
        return expression

    # --- the drawn style

    def styled(self, identity, strength, style):
        """A head with an identity, in the resting expression and a style."""
        points = self.reshaped(self.head.shaped(identity, self.expression), strength, style)
        plain, full = style.smoothing
        return self.evened(points, plain + full * min(strength, 1))

    def reshaped(self, points, k, style):
        """Tells the landmarks, lids, cheeks and skull where to go, and warps everything else along."""
        marks = self.landmarks(points)
        goal = marks.copy()
        eye_line = marks[36:48, 1].mean()
        chin = marks[8]
        for i in range(17):  # jaw line, more toward the chin
            t = np.clip((eye_line - marks[i, 1]) / (eye_line - chin[1]), 0, 1)
            evenly = style.jaw_evenly + (1 - style.jaw_evenly) * t
            goal[i, 0] *= 1 - k * style.jaw * t**1.2 * evenly
            goal[i, 1] += k * style.chin * t
            goal[i, 2] += k * style.chin_ahead * t**3
        for i in range(17, 27):  # brows
            goal[i, 1] += k * style.brow_up
            goal[i, 2] += k * style.brow_ahead
        root = marks[27]
        for i in range(27, 36):  # nose, more toward its tip
            t = np.clip((root[1] - marks[i, 1]) / (root[1] - marks[33, 1]), 0, 1)
            goal[i, 0] *= 1 - k * style.nose
            goal[i, 1] += k * style.nose_up * t
            goal[i, 2] -= k * style.nose_back * t
        middle = marks[48:68].mean(0)
        for i in range(48, 68):  # mouth
            from_middle = marks[i] - middle
            side = min(1, abs(from_middle[0]) / abs(marks[54, 0] - middle[0]))
            lift = k * (style.nose_up * 0.45 + style.smile * side**2.2)
            goal[i, 0] = middle[0] + from_middle[0] * (1 + k * style.mouth)
            goal[i, 1] = middle[1] + from_middle[1] * (1 + k * style.lip * (1 - side**3)) + lift
            goal[i, 2] += k * style.mouth_ahead * (1 - side) - k * 0.0008 * side

        # The eyes' own landmarks are left out: the whole edge of each lid is moved instead.
        keep = np.ones(68, bool)
        keep[36:48] = False
        source = [marks[keep]]
        target = [goal[keep]]
        globes = []
        for eye, cornea, lid, sign in zip(self.eyes, self.corneas, self.lids, (1, -1)):
            centre = points[cornea].mean(0)
            larger = np.array([1 + style.eye[0] * k, 1 + style.eye[1] * k, 1 + style.eye[0] * k])
            move = np.array([sign * 0.0006, -0.0012, -0.0030]) * k
            source.append(points[lid])
            target.append(centre + (points[lid] - centre) * larger + move)
            globes.append((eye, centre, 1 + style.eye[0] * k, move))
        ahead = np.nonzero(self.head.is_skin & (points[:, 2] > 0.03))[0]
        for sign in (1, -1):
            cheekbone = np.array([sign * abs(marks[1, 0]) * 0.62, eye_line - 0.026, 0])
            nearest = ahead[np.argmin(((points[ahead] - cheekbone)[:, :2] ** 2).sum(1))]
            source.append(points[nearest : nearest + 1])
            target.append(source[-1] + np.array([0, 0.001, 1]) * style.cheek * k)
        still = points[self.still].copy()
        held = still.copy()
        neck = still[:, 1] < chin[1] - 0.01
        held[neck, 0] *= 1 - k * style.neck[0]
        held[neck, 2] = held[neck, 2] * (1 - k * style.neck[1])
        source.append(still)
        target.append(held)

        source = np.concatenate(source)
        target = np.concatenate(target)
        # Two goals for one place would make the warp unsolvable.
        _, once = np.unique(np.round(source, 5), axis=0, return_index=True)
        warped = warp(points, source[once], target[once])
        # A globe must stay a ball, so it is scaled whole instead of warped.
        for eye, centre, scale, move in globes:
            warped[eye] = centre + (points[eye] - centre) * scale + move
        return warped

    def evened(self, points, amount):
        """Smooths the bags under the eyes, which larger eyes would drag into creases."""
        marks = self.landmarks(points)
        weight = np.zeros(len(points))
        for lower_lid in ([40, 41], [46, 47]):
            centre = marks[lower_lid].mean(0)
            local = (points - centre - [0, -0.0125, 0]) / [0.021, 0.0075, 0.03]
            weight = np.maximum(weight, np.exp(-(local**2).sum(1)))
        # The lids' edges themselves stay sharp: nothing within 1.5 mm of one moves.
        rim = np.concatenate(self.lids)
        distance = np.full(len(points), 9.0)
        near = np.nonzero(weight > 0.02)[0]
        distance[near] = np.linalg.norm(points[near][:, None] - points[rim][None], axis=2).min(1)
        weight = weight * np.clip((distance - 0.0015) / 0.004, 0, 1) * self.head.is_skin * amount

        # Each point goes toward its neighbours' middle, along its normal alone, so the texture does not slide.
        result = points.copy()
        normal = normals(points, self.triangles)
        a, b = self.skin_edges.T
        for _ in range(30):
            total = np.zeros_like(result)
            np.add.at(total, a, result[b])
            np.add.at(total, b, result[a])
            move = total / self.neighbours - result
            result += ((move * normal).sum(1, keepdims=True) * normal) * weight[:, None] * 0.6
        return result
