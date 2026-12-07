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
    // CSS rotates in a y-down, z-toward-viewer space. Our world is y-up,
    // so X and Z rotations flip sign; Y keeps its direction.
    const rz = -(angle.z || 0) * DEG;
    const ry = (angle.y || 0) * DEG;
    const rx = -(angle.x || 0) * DEG;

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

  function normalize(vector) {
    const length = Math.hypot(vector[0], vector[1], vector[2]) || 1;
    return [vector[0] / length, vector[1] / length, vector[2] / length];
  }

  function dot(a, b) {
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  }

  function cssColor(r, g, b, alpha = 1) {
    const red = Math.round(clamp(r, 0, 1) * 255);
    const green = Math.round(clamp(g, 0, 1) * 255);
    const blue = Math.round(clamp(b, 0, 1) * 255);
    return `rgba(${red}, ${green}, ${blue}, ${alpha})`;
  }

  let meshCache = null;

  function mesh() {
    if (!meshCache) meshCache = buildRoundedCubeMesh();
    return meshCache;
  }

  function drawDisc(ctx, center3d, u, v, radius, view, color) {
    const segments = 16;
    ctx.beginPath();
    for (let i = 0; i < segments; i += 1) {
      const angle = (i * Math.PI * 2) / segments;
      const cos = Math.cos(angle) * radius;
      const sin = Math.sin(angle) * radius;
      const point = [
        center3d[0] + u[0] * cos + v[0] * sin,
        center3d[1] + u[1] * cos + v[1] * sin,
        center3d[2] + u[2] * cos + v[2] * sin,
      ];
      const projected = projectPoint(point, view);
      if (i === 0) ctx.moveTo(projected[0], projected[1]);
      else ctx.lineTo(projected[0], projected[1]);
    }
    ctx.closePath();
    ctx.fillStyle = color;
    ctx.fill();
  }

  const LIGHT_DIR = normalize([-0.38, 0.54, 0.75]);
  const FILL_DIR = normalize([0.42, -0.28, 0.52]);
  const VIEW_POS = [0, 0, CAM_DIST];

  function drawDie(ctx, rect, value, angle, held, hovered, dimmed, lift) {
    const centerX = rect.x + rect.width * 0.5;
    const centerY = rect.y + rect.height * 0.5;
    const halfPx = Math.min(rect.width, rect.height) * 0.5;
    const view = { centerX, centerY, halfPx, lift };
    const shadowScale = 1 + lift * 0.14;
    const shadowAlpha = clamp(0.34 - lift * 0.09, 0.1, 0.34);

    ctx.beginPath();
    ctx.ellipse(
      centerX + 6 + lift * 10,
      centerY + 10 + lift * 14,
      halfPx * 1.1 * shadowScale,
      halfPx * 0.86 * shadowScale,
      0,
      0,
      Math.PI * 2,
    );
    ctx.fillStyle = `rgba(5, 20, 13, ${shadowAlpha})`;
    ctx.fill();

    if (held) {
      ctx.beginPath();
      ctx.arc(centerX, centerY, halfPx * 1.36, 0, Math.PI * 2);
      ctx.fillStyle = 'rgba(245, 199, 61, 0.22)';
      ctx.fill();
    } else if (hovered && !dimmed) {
      ctx.beginPath();
      ctx.arc(centerX, centerY, halfPx * 1.3, 0, Math.PI * 2);
      ctx.fillStyle = 'rgba(255, 255, 255, 0.14)';
      ctx.fill();
    }

    const visible = [];
    for (const quad of mesh()) {
      const world = quad.verts.map((vertex) => rotateEuler(vertex, angle));
      const screen = world.map((point) => projectPoint(point, view));
      const area1 =
        (screen[1][0] - screen[0][0]) * (screen[2][1] - screen[0][1]) -
        (screen[1][1] - screen[0][1]) * (screen[2][0] - screen[0][0]);
      const area2 =
        (screen[2][0] - screen[0][0]) * (screen[3][1] - screen[0][1]) -
        (screen[2][1] - screen[0][1]) * (screen[3][0] - screen[0][0]);
      if (area1 >= 0 && area2 >= 0) continue;

      const worldCenter = rotateEuler(quad.center, angle);
      const normal = normalize(rotateEuler(quad.normal, angle));
      const toCam = normalize([
        VIEW_POS[0] - worldCenter[0],
        VIEW_POS[1] - worldCenter[1],
        VIEW_POS[2] - worldCenter[2],
      ]);
      const ndotv = clamp(dot(normal, toCam), 0, 1);
      const diffuse = Math.max(0, dot(normal, LIGHT_DIR));
      const fill = Math.max(0, dot(normal, FILL_DIR)) * 0.12;
      const halfVector = normalize([
        LIGHT_DIR[0] + toCam[0],
        LIGHT_DIR[1] + toCam[1],
        LIGHT_DIR[2] + toCam[2],
      ]);
      const specular =
        Math.pow(Math.max(0, dot(normal, halfVector)), quad.isFlat ? 18 : 22) *
        (quad.isFlat ? 0.05 : 0.22);
      const shade = 0.68 + 0.3 * diffuse + fill;
      let red = Math.min(1, 0.98 * shade + specular);
      let green = Math.min(1, 0.96 * shade + specular);
      let blue = Math.min(1, 0.9 * shade + specular * 0.92);

      if (held) {
        const rim = Math.pow(1 - ndotv, 1.65) * 0.62;
        red = Math.min(1, red * 1.02 * (1 - rim) + 0.88 * rim);
        green = Math.min(1, green * 0.98 * (1 - rim) + 0.65 * rim);
        blue = Math.min(1, blue * 0.85 * (1 - rim) + 0.14 * rim);
      } else {
        const edgeShadow = 1 - Math.pow(1 - ndotv, 2.6) * 0.28;
        red *= edgeShadow;
        green *= edgeShadow;
        blue *= edgeShadow;
      }

      if (hovered && !held && !dimmed) {
        red = Math.min(1, red + 0.04);
        green = Math.min(1, green + 0.04);
        blue = Math.min(1, blue + 0.03);
      }

      if (dimmed) {
        red *= 0.84;
        green *= 0.86;
        blue *= 0.84;
      }

      visible.push({
        depth: worldCenter[2],
        points: screen,
        color: cssColor(red, green, blue, 1),
      });
    }

    visible.sort((a, b) => a.depth - b.depth);
    ctx.lineWidth = 0.7;
    ctx.lineJoin = 'round';
    for (const quad of visible) {
      const [p0, p1, p2, p3] = quad.points;
      ctx.beginPath();
      ctx.moveTo(p0[0], p0[1]);
      ctx.lineTo(p1[0], p1[1]);
      ctx.lineTo(p2[0], p2[1]);
      ctx.lineTo(p3[0], p3[1]);
      ctx.closePath();
      ctx.fillStyle = quad.color;
      ctx.fill();
      ctx.strokeStyle = quad.color;
      ctx.stroke();
    }

    for (const face of CUBE_FACES) {
      const normal = normalize(rotateEuler(face.normal, angle));
      const toCam = normalize([
        VIEW_POS[0] - normal[0],
        VIEW_POS[1] - normal[1],
        VIEW_POS[2] - normal[2],
      ]);
      if (dot(normal, toCam) <= 0.05) continue;

      const u = rotateEuler(face.u, angle);
      const v = rotateEuler(face.v, angle);
      const diffuse = clamp(dot(normal, LIGHT_DIR), 0, 1);
      for (const [px, py] of pipOffsets(face.value)) {
        const center = [
          normal[0] * 1.001 + u[0] * px + v[0] * py,
          normal[1] * 1.001 + u[1] * px + v[1] * py,
          normal[2] * 1.001 + u[2] * px + v[2] * py,
        ];
        const rim = [
          center[0] + u[0] * 0.022 - v[0] * 0.026,
          center[1] + u[1] * 0.022 - v[1] * 0.026,
          center[2] + u[2] * 0.022 - v[2] * 0.026,
        ];
        drawDisc(ctx, rim, u, v, PIP_RADIUS * 1.04, view, cssColor(1, 0.99, 0.96, 0.36 * diffuse));
        drawDisc(ctx, center, u, v, PIP_RADIUS, view, cssColor(0.11, 0.12, 0.16, 1));
      }
    }
  }

  function create(canvas) {
    if (!canvas || typeof canvas.getContext !== 'function') return null;
    let ctx;
    try {
      ctx = canvas.getContext('2d');
    } catch (error) {
      return null;
    }
    if (!ctx) return null;

    let width = 0;
    let height = 0;
    let rects = [];

    function resize(nextWidth, nextHeight, dpr = 1) {
      width = nextWidth;
      height = nextHeight;
      canvas.width = Math.ceil(width * dpr);
      canvas.height = Math.ceil(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, width, height);
    }

    function setRects(nextRects) {
      rects = nextRects.slice();
    }

    function draw(model) {
      ctx.clearRect(0, 0, width, height);
      for (let i = 0; i < rects.length; i += 1) {
        const value = model.values[i];
        if (!value) continue;
        drawDie(
          ctx,
          rects[i],
          value,
          model.angles[i] || { x: 0, y: 0, z: 0 },
          Boolean(model.held[i]),
          Boolean(model.hovered[i]),
          Boolean(model.dimmed[i]),
          model.lifts[i] || 0,
        );
      }
    }

    return { resize, setRects, draw };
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
    create,
  };
});
