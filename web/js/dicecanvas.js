(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelDiceCanvas = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const DIE_CORNER_RADIUS = 0.24;
  const CAM_DIST = 5.4;
  const PIP_RADIUS = 0.155;
  const DEG = Math.PI / 180;

  const CUBE_FACES = [
    {
      value: 1,
      normal: [0, 0, 1],
      u: [1, 0, 0],
      v: [0, 1, 0],
    },
    {
      value: 6,
      normal: [0, 0, -1],
      u: [-1, 0, 0],
      v: [0, 1, 0],
    },
    {
      value: 2,
      normal: [0, 1, 0],
      u: [1, 0, 0],
      v: [0, 0, -1],
    },
    {
      value: 5,
      normal: [0, -1, 0],
      u: [1, 0, 0],
      v: [0, 0, 1],
    },
    {
      value: 3,
      normal: [1, 0, 0],
      u: [0, 0, -1],
      v: [0, 1, 0],
    },
    {
      value: 4,
      normal: [-1, 0, 0],
      u: [0, 0, 1],
      v: [0, 1, 0],
    },
  ];

  function clamp(value, min, max) {
    return Math.min(max, Math.max(min, value));
  }

  function projectToRoundedCube(point, radius) {
    const inner = 1 - radius;
    const clamped = [
      clamp(point[0], -inner, inner),
      clamp(point[1], -inner, inner),
      clamp(point[2], -inner, inner),
    ];
    const diff = [
      point[0] - clamped[0],
      point[1] - clamped[1],
      point[2] - clamped[2],
    ];
    const length = Math.hypot(diff[0], diff[1], diff[2]);
    const normal = length > 1e-9
      ? [diff[0] / length, diff[1] / length, diff[2] / length]
      : [0, 0, 1];
    return {
      position: [
        clamped[0] + normal[0] * radius,
        clamped[1] + normal[1] * radius,
        clamped[2] + normal[2] * radius,
      ],
      normal,
    };
  }

  function buildRoundedCubeMesh(radius = DIE_CORNER_RADIUS) {
    const r = radius;
    const inner = 1 - r;
    const t1 = inner + r * Math.tan(Math.PI / 12);
    const t2 = inner + r * Math.tan(Math.PI / 6);
    const grid = [-1, -t2, -t1, -inner, 0, inner, t1, t2, 1];
    const count = grid.length - 1;
    const quads = [];

    for (const face of CUBE_FACES) {
      for (let j = 0; j < count; j += 1) {
        for (let i = 0; i < count; i += 1) {
          const u0 = grid[i];
          const u1 = grid[i + 1];
          const v0 = grid[j];
          const v1 = grid[j + 1];

          const corner = (u, v) => {
            const point = [
              face.normal[0] + face.u[0] * u + face.v[0] * v,
              face.normal[1] + face.u[1] * u + face.v[1] * v,
              face.normal[2] + face.u[2] * u + face.v[2] * v,
            ];
            return projectToRoundedCube(point, r);
          };

          const p00 = corner(u0, v0);
          const p10 = corner(u1, v0);
          const p11 = corner(u1, v1);
          const p01 = corner(u0, v1);

          const center = [
            (p00.position[0] + p10.position[0] + p11.position[0] + p01.position[0]) * 0.25,
            (p00.position[1] + p10.position[1] + p11.position[1] + p01.position[1]) * 0.25,
            (p00.position[2] + p10.position[2] + p11.position[2] + p01.position[2]) * 0.25,
          ];
          const summed = [
            p00.normal[0] + p10.normal[0] + p11.normal[0] + p01.normal[0],
            p00.normal[1] + p10.normal[1] + p11.normal[1] + p01.normal[1],
            p00.normal[2] + p10.normal[2] + p11.normal[2] + p01.normal[2],
          ];
          const normalLength = Math.hypot(summed[0], summed[1], summed[2]) || 1;
          const normal = [
            summed[0] / normalLength,
            summed[1] / normalLength,
            summed[2] / normalLength,
          ];
          const isFlat =
            u0 >= -inner - 1e-4 &&
            u1 <= inner + 1e-4 &&
            v0 >= -inner - 1e-4 &&
            v1 <= inner + 1e-4;

          quads.push({
            verts: [p00.position, p10.position, p11.position, p01.position],
            center,
            normal,
            isFlat,
          });
        }
      }
    }

    return quads;
  }

  function pipOffsets(value) {
    const d = 0.45;
    switch (value) {
      case 1:
        return [[0, 0]];
      case 2:
        return [[-d, -d], [d, d]];
      case 3:
        return [[-d, -d], [0, 0], [d, d]];
      case 4:
        return [[-d, -d], [d, -d], [-d, d], [d, d]];
      case 5:
        return [[-d, -d], [d, -d], [0, 0], [-d, d], [d, d]];
      case 6:
        return [[-d, -d], [d, -d], [-d, 0], [d, 0], [-d, d], [d, d]];
      default:
        return [];
    }
  }

  function rotateEuler(point, angle) {
    const rz = (angle.z || 0) * DEG;
    const ry = (angle.y || 0) * DEG;
    const rx = (angle.x || 0) * DEG;

    let x = point[0];
    let y = point[1];
    let z = point[2];

    let cos = Math.cos(rz);
    let sin = Math.sin(rz);
    const zx = x * cos - y * sin;
    const zy = x * sin + y * cos;
    x = zx;
    y = zy;

    cos = Math.cos(ry);
    sin = Math.sin(ry);
    const yx = x * cos + z * sin;
    const yz = -x * sin + z * cos;
    x = yx;
    z = yz;

    cos = Math.cos(rx);
    sin = Math.sin(rx);
    const xy = y * cos - z * sin;
    const xz = y * sin + z * cos;
    y = xy;
    z = xz;

    return [x, y, z];
  }

  function projectPoint(point, view) {
    const lift = view.lift || 0;
    const boost = 1 + lift * 0.13;
    const scale = view.halfPx * 4.45 * boost;
    const depth = Math.max(CAM_DIST - point[2], 1.2);
    return [
      view.centerX + (point[0] * scale) / depth,
      view.centerY - lift * 22 - (point[1] * scale) / depth,
    ];
  }

  function bezierComponent(t, p1, p2) {
    const inv = 1 - t;
    return 3 * inv * inv * t * p1 + 3 * inv * t * t * p2 + t * t * t;
  }

  function rollEase(t) {
    if (t <= 0) return 0;
    if (t >= 1) return 1;
    let low = 0;
    let high = 1;
    for (let i = 0; i < 20; i += 1) {
      const mid = (low + high) * 0.5;
      if (bezierComponent(mid, 0.2, 0.25) < t) low = mid;
      else high = mid;
    }
    return bezierComponent((low + high) * 0.5, 0.75, 1);
  }

  function interpolateAngles(from, to, t) {
    const eased = rollEase(t);
    return {
      x: from.x + (to.x - from.x) * eased,
      y: from.y + (to.y - from.y) * eased,
      z: from.z + (to.z - from.z) * eased,
    };
  }

  function bounceHeight(t) {
    const time = clamp(t, 0, 1);
    if (time < 0.58) {
      const u = time / 0.58;
      return 4 * u * (1 - u) * 2.15;
    }
    if (time < 0.84) {
      const u = (time - 0.58) / 0.26;
      return 4 * u * (1 - u) * 0.72;
    }
    const u = (time - 0.84) / 0.16;
    return 4 * u * (1 - u) * 0.16;
  }

  function supports(win) {
    const target = win || (typeof window !== 'undefined' ? window : null);
    if (!target || !target.document || typeof target.document.createElement !== 'function') {
      return false;
    }
    try {
      const canvas = target.document.createElement('canvas');
      return Boolean(canvas && typeof canvas.getContext === 'function' && canvas.getContext('2d'));
    } catch (error) {
      return false;
    }
  }

  return {
    DIE_CORNER_RADIUS,
    CAM_DIST,
    PIP_RADIUS,
    CUBE_FACES,
    buildRoundedCubeMesh,
    pipOffsets,
    rotateEuler,
    projectPoint,
    rollEase,
    interpolateAngles,
    bounceHeight,
    supports,
  };
});
