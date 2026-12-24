"""Reads the GNM v4.0 files and finds, for every point of the head model, the same point on the body model.

The body model carries a head of its own, but the better face data (identity decoder, 68 landmarks, named
expressions) is made for the separate head model. Both heads are the same mesh with the skin's points in another
order, so one table of indices joins them.
"""

from pathlib import Path

import numpy as np

from geometry import quad_edges

# The skin's points come first in the head model; from here on (eyes, teeth, tongue) both models agree on the order.
FIRST_INNER_POINT = 12466


def read(path):
    # allow_pickle stays off: a data file must not be able to run code.
    return np.load(path, allow_pickle=False)


def vertex_groups(file):
    return dict(zip(file["vertex_group_names"].tolist(), file["vertex_groups"]))


class Body:
    """The whole-body model: mean, identity directions, skeleton and texture layout."""

    def __init__(self, path):
        file = read(path)
        self.points = file["template_vertex_positions"].astype(float)
        self.identity = file["vertex_identity_basis"].astype(float)
        self.identity_names = file["identity_names"].tolist()
        self.joints = file["template_joint_positions"].astype(float)
        self.joint_identity = file["joint_identity_basis"].astype(float)
        self.joint_names = file["joint_names"].tolist()
        self.parents = file["joint_parent_indices"]
        self.skinning = file["skinning_weights"]
        # The deformation rig is the skeleton plus twist bones along the limbs, which keep a turned forearm round.
        self.rig_names = file["deformation_rig/joint_names"].tolist()
        self.rig_weights = file["deformation_rig/skinning_weights"].astype(float)
        self.rig_controls = file["deformation_rig/control_joint_indices"]
        self.twist_fractions = file["deformation_rig/twist_fractions"]
        self.mirror = file["mirror_indices"]
        self.groups = vertex_groups(file)
        self.quads = file["quads"]
        self.quad_uvs = file["quad_uvs"].astype(float)
        self.triangles = file["triangles"]
        self.is_skin = self.groups["skin"] > 0.5

    def joint(self, name):
        return self.joint_names.index(name)

    def held_by(self, *names):
        """How much of each point hangs on the named joints together."""
        return sum(self.skinning[self.joint(name)] for name in names)


class Head:
    """The head model: mean, identity and expression directions."""

    def __init__(self, path):
        file = read(path)
        self.points = file["template_vertex_positions"].astype(float)
        self.identity = file["vertex_identity_basis"].astype(float)
        self.expression = file["expression_basis"].astype(float)
        self.expression_names = file["expression_names"].tolist()
        self.groups = vertex_groups(file)
        self.quads = file["quads"]
        self.is_skin = self.groups["skin_exterior"] > 0.5

    def shaped(self, identity, expression):
        return self.points + np.tensordot(identity, self.identity, 1) + np.tensordot(expression, self.expression, 1)

    def eye_rims(self):
        """The points of the lids' edges: skin next to the inside of the socket."""
        socket = self.groups["eye_sockets"] > 0.5
        edges = quad_edges(self.quads)
        crossing = edges[socket[edges[:, 0]] != socket[edges[:, 1]]]
        outside = np.where(socket[crossing][:, 0], crossing[:, 1], crossing[:, 0])
        rim = np.unique(outside)
        return rim[self.groups["skin"][rim] > 0.5]


class Decoder:
    """GNM's small network that turns 64 random numbers, a sex and one of four groups into a face identity."""

    SEXES = 2
    GROUPS = 4

    def __init__(self, path):
        file = read(path)
        self.layers = [(file[f"kernel_{i}"], file[f"bias_{i}"]) for i in range(5)]
        self.activations = [str(name) for name in file["activations"]]
        self.latent = int(file["latent_dim"])

    def identity(self, sex, group, latent):
        x = np.zeros((1, self.latent + self.SEXES + self.GROUPS), np.float32)
        x[0, : self.latent] = latent
        x[0, self.latent + sex] = 1
        x[0, self.latent + self.SEXES + group] = 1
        for (kernel, bias), activation in zip(self.layers, self.activations):
            x = x @ kernel + bias
            if activation == "relu":
                x = np.maximum(x, 0)
        return x[0]

    def average(self, sex):
        """The middle face of one sex, all four groups counting the same."""
        middle = np.zeros(self.latent)
        return np.mean([self.identity(sex, group, middle) for group in range(self.GROUPS)], 0)


class Expressions:
    """Expressions with names (jaw_drop, eyes_closed_l ...) as moves of the body model's points."""

    def __init__(self, path, body, on_body):
        file = read(path)
        self.names = file["expression_names"].tolist()
        self.moves = file["expression_basis"]
        self.count = len(body.points)
        self.on_body = on_body

    def __call__(self, **strengths):
        total = np.zeros((self.count, 3))
        for name, strength in strengths.items():
            total[self.on_body] += self.moves[self.names.index(name)] * strength
        return total


class Gnm:
    def __init__(self, folder):
        folder = Path(folder)
        self.body = Body(folder / "gnm_body.npz")
        self.head = Head(folder / "gnm_head.npz")
        self.decoder = Decoder(folder / "identity_decoder_model.npz")
        rows = [line.split() for line in (folder / "head_sparse_68.txt").read_text().splitlines() if line.strip()]
        # Each landmark is a place inside a triangle: three points of the head model and their shares.
        self.landmark_points = np.array([[int(row[i]) for i in (0, 2, 4)] for row in rows])
        self.landmark_shares = np.array([[float(row[i]) for i in (1, 3, 5)] for row in rows])
        self.on_body = match_head_to_body(folder, self.body, self.head)
        self.expressions = Expressions(folder / "gnm_openxr_head.npz", self.body, self.on_body)

    def spread(self, values):
        """Values of the head model's points, laid out over the body model's points, with 0 elsewhere."""
        result = np.zeros(len(self.body.points), np.asarray(values).dtype)
        result[self.on_body] = values
        return result

    def head_group(self, name):
        """Which points of the body model belong to a group of the head model."""
        return self.spread(self.head.groups[name] > 0.5)


def match_head_to_body(folder, body, head):
    """For every point of the head model, the index of the same point on the body model.

    The two rest shapes differ by up to 30 mm, so nearness says nothing. The expression directions do: a point
    moves the same way in both models. Points that no expression moves are then found from their neighbours.
    """
    candidates = np.nonzero(body.groups["head"] > 0.5)[0]
    count = len(candidates)
    head_moves = read(folder / "gnm_head.npz")["expression_basis"].transpose(1, 0, 2).reshape(count, -1) * 1e3
    body_moves = read(folder / "gnm_body.npz")["expression_basis"][:, candidates]
    body_moves = body_moves.transpose(1, 0, 2).reshape(count, -1) * 1e3
    # 48 random mixes of the 1149 numbers tell the points apart as well as all of them, and far faster.
    mixes = np.random.default_rng(0).normal(size=(head_moves.shape[1], 48))
    distance, nearest = two_nearest(head_moves @ mixes, body_moves @ mixes)
    moving = np.linalg.norm(head_moves, axis=1) > 0.5
    sure = moving & (distance[:, 0] < 1e-2) & (distance[:, 1] > 10 * distance[:, 0] + 1e-3)

    match = np.full(count, -1)
    match[sure] = candidates[nearest[sure, 0]]
    match[FIRST_INNER_POINT:] = candidates[FIRST_INNER_POINT:]
    spread_over_quads(match, head.quads, body.quads)
    if (match < 0).any() or len(set(match.tolist())) != count:
        raise ValueError("the head and the body model do not match point for point: are both files GNM v4.0?")
    return match


def two_nearest(queries, points):
    distances, indices = [], []
    lengths = (points * points).sum(1)
    for start in range(0, len(queries), 1000):
        part = queries[start : start + 1000]
        square = np.maximum((part * part).sum(1)[:, None] + lengths - 2 * part @ points.T, 0)
        index = np.argpartition(square, 1, 1)[:, :2]
        order = np.argsort(np.take_along_axis(square, index, 1), 1)
        index = np.take_along_axis(index, order, 1)
        distances.append(np.linalg.norm(part[:, None] - points[index], axis=2))
        indices.append(index)
    return np.concatenate(distances), np.concatenate(indices)


def spread_over_quads(match, head_quads, body_quads):
    """Fills the gaps: where two corners of a quad are known, the quad on the other mesh gives the other two."""
    quad_at = {}
    for index, quad in enumerate(body_quads):
        for k in range(4):
            quad_at[(int(quad[k]), int(quad[(k + 1) % 4]))] = (index, k)
    waiting = list(range(len(head_quads)))
    changed = True
    while changed:
        changed = False
        still_waiting = []
        for index in waiting:
            quad = head_quads[index]
            known = match[quad]
            if (known >= 0).all():
                continue
            for k in range(4):
                edge = (int(known[k]), int(known[(k + 1) % 4]))
                if edge not in quad_at:
                    continue
                other, start = quad_at[edge]
                for step in (2, 3):
                    point = quad[(k + step) % 4]
                    if match[point] < 0:
                        match[point] = body_quads[other][(start + step) % 4]
                        changed = True
                break
            else:
                still_waiting.append(index)
        waiting = still_waiting
