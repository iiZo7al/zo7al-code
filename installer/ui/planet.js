// The owner's Z with Saturn's ring around it. The ring is drawn as flat circles and tilted, so what turns on it turns in depth.
// The half behind the Z and the half in front of it are the same drawing, each showing its own side.
const Planet = (() => {
  const R = 172;
  const half = (side) => `<svg class="ring ${side}" viewBox="-210 -130 420 260" aria-hidden="true">
    <defs><clipPath id="pl-${side}"><rect x="-300" y="${side === 'back' ? -300 : 0}" width="600" height="300"/></clipPath></defs>
    <g transform="rotate(-16)"><g transform="scale(1 .27)" clip-path="url(#pl-${side})">
      <circle class="band b1" r="${R}"/><circle class="band b2" r="${R - 19}"/><circle class="band b3" r="${R + 17}"/>
      <circle class="dust d1" r="${R + 17}"/><circle class="dust d2" r="${R - 19}"/>
      <circle class="fill" r="${R}" pathLength="100"/>
    </g><circle class="moon" r="7"/></g></svg>`;
  return (el) => {
    el.innerHTML = `${half('back')}<img src="mark.webp" alt="" draggable="false">${half('front')}`;
    const fills = el.querySelectorAll('.fill'), moons = el.querySelectorAll('.moon');
    let shown = 0, goal = 0, raf = 0, on = () => {};
    const draw = () => {
      // starts at the left tip, passes in front of the Z, and comes back behind it
      const a = Math.PI - shown * 2 * Math.PI, x = R * Math.cos(a), y = R * 0.27 * Math.sin(a);
      fills.forEach((f) => { f.style.strokeDasharray = `${shown * 100} 100`; });
      moons.forEach((m, i) => { m.setAttribute('cx', x); m.setAttribute('cy', y); m.style.visibility = (y >= 0) === (i === 1) ? 'visible' : 'hidden'; m.setAttribute('r', 7 + y / 24); });
      on(shown);
    };
    const step = () => {
      shown += (goal - shown) * 0.12;
      if (Math.abs(goal - shown) < 0.0015) shown = goal;
      draw();
      raf = shown === goal ? 0 : requestAnimationFrame(step);
    };
    draw();
    return {
      set(p) { goal = p; if (matchMedia('(prefers-reduced-motion: reduce)').matches) { shown = p; draw(); } else if (!raf) raf = requestAnimationFrame(step); },
      reset() { cancelAnimationFrame(raf); raf = 0; shown = goal = 0; draw(); },
      watch(f) { on = f; },
      settled: () => shown === goal,
    };
  };
})();
