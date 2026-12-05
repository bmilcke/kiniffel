(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelDice = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const BASE_ROTATION = {
    1: { x: 0, y: 0, z: 0 },
    6: { x: 0, y: 180, z: 0 },
    3: { x: 0, y: -90, z: 0 },
    4: { x: 0, y: 90, z: 0 },
    2: { x: -90, y: 0, z: 0 },
    5: { x: 90, y: 0, z: 0 },
  };

  function restRotation(value, index) {
    const base = BASE_ROTATION[value] || BASE_ROTATION[1];
    return {
      x: base.x + (index % 2 === 0 ? 8 : -8),
      y: base.y + ((index % 3) - 1) * 5,
      z: base.z,
    };
  }

  function atLeast(from, target, extra) {
    let angle = target;
    while (angle < from + extra) angle += 360;
    return angle;
  }

  function rollTo(from, value, index, random = Math.random) {
    const target = restRotation(value, index);
    const turns = 2 + Math.floor(random() * 2);
    const extra = turns * 360;
    return {
      from: { x: from.x, y: from.y, z: from.z },
      to: {
        x: atLeast(from.x, target.x, extra),
        y: atLeast(from.y, target.y, extra),
        z: atLeast(from.z, target.z, 360),
      },
      target,
    };
  }

  function supports3d(win) {
    return Boolean(
      win &&
        win.CSS &&
        win.CSS.supports &&
        win.CSS.supports('transform-style', 'preserve-3d'),
    );
  }

  return { BASE_ROTATION, restRotation, rollTo, supports3d };
});
