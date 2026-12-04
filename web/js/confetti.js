(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelConfetti = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const COLORS = ['#e0a52b', '#f2c14e', '#f4edd8', '#2f8f5b', '#b5483c', '#7fb4ff'];
  const MAX_PIECES = 230;
  const DURATION_MS = 10000;

  function create(canvas) {
    if (!canvas || typeof canvas.getContext !== 'function') {
      return { trigger() {}, stop() {}, resize() {} };
    }
    const context = canvas.getContext('2d');
    let pieces = [];
    let running = false;
    let startedAt = 0;
    let animation = null;
    let width = 0;
    let height = 0;

    function resize() {
      const ratio = Math.min(2, window.devicePixelRatio || 1);
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.floor(width * ratio);
      canvas.height = Math.floor(height * ratio);
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      context.setTransform(ratio, 0, 0, ratio, 0, 0);
    }

    function addPiece(fromTop) {
      const side = Math.random() < 0.5 ? -1 : 1;
      const x = fromTop ? Math.random() * width : side < 0 ? -10 : width + 10;
      const y = fromTop ? -10 : Math.random() * height * 0.35;
      const speed = 140 + Math.random() * 220;
      const angle = fromTop ? Math.PI / 2 + (Math.random() - 0.5) * 0.8 : Math.PI / 2 + side * (Math.random() * 0.5);
      pieces.push({
        x,
        y,
        vx: Math.cos(angle) * speed,
        vy: Math.sin(angle) * speed - (fromTop ? 0 : 100),
        size: 5 + Math.random() * 7,
        rotation: Math.random() * Math.PI * 2,
        spin: (Math.random() - 0.5) * 10,
        color: COLORS[Math.floor(Math.random() * COLORS.length)],
        life: 0,
      });
    }

    function spawnBurst() {
      for (let i = 0; i < 176 && pieces.length < MAX_PIECES; i += 1) addPiece(i % 3 === 0);
    }

    function frame(now) {
      if (!running) return;
      const elapsed = now - startedAt;
      context.clearRect(0, 0, width, height);
      if (elapsed > 620 && elapsed < 900) spawnBurst();
      if (elapsed < 6500 && Math.random() < 0.35 && pieces.length < MAX_PIECES) addPiece(true);

      pieces = pieces.filter((piece) => piece.life < DURATION_MS);
      for (const piece of pieces) {
        piece.life += 16;
        piece.x += piece.vx / 60;
        piece.y += piece.vy / 60;
        piece.vy += 3.2;
        piece.vx *= 0.995;
        piece.rotation += piece.spin / 60;
        const alpha = Math.max(0, 1 - Math.max(0, elapsed - (DURATION_MS - 1200)) / 1200);
        context.save();
        context.globalAlpha = alpha;
        context.translate(piece.x, piece.y);
        context.rotate(piece.rotation);
        context.fillStyle = piece.color;
        context.fillRect(-piece.size / 2, -piece.size / 2, piece.size, piece.size * 0.65);
        context.restore();
      }

      if (elapsed >= DURATION_MS) {
        stop();
        return;
      }
      animation = requestAnimationFrame(frame);
    }

    function trigger() {
      if (window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
      stop();
      resize();
      pieces = [];
      running = true;
      startedAt = performance.now();
      spawnBurst();
      animation = requestAnimationFrame(frame);
    }

    function stop() {
      running = false;
      if (animation !== null) cancelAnimationFrame(animation);
      animation = null;
      pieces = [];
      if (width && height) context.clearRect(0, 0, width, height);
    }

    resize();
    return { trigger, stop, resize };
  }

  return { create };
});
