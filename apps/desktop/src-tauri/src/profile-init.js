// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
(() => {
  if (window.top !== window) return;
  const metrics = {
    callbacks: 0,
    shaderDraws: 0,
    contexts: 0,
    geometryReads: 0,
    paint: {},
    overviewReadyMs: null,
  };
  const raf = window.requestAnimationFrame;
  window.requestAnimationFrame = callback => raf.call(window, time => {
    metrics.callbacks++;
    callback(time);
  });
  const draw = WebGL2RenderingContext.prototype.drawArrays;
  WebGL2RenderingContext.prototype.drawArrays = function (...args) {
    metrics.shaderDraws++;
    return draw.apply(this, args);
  };
  const context = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (type, ...args) {
    if (type === 'webgl2') metrics.contexts++;
    return context.call(this, type, ...args);
  };
  const rect = Element.prototype.getBoundingClientRect;
  Element.prototype.getBoundingClientRect = function () {
    metrics.geometryReads++;
    return rect.call(this);
  };
  const readiness = new MutationObserver(() => {
    if (document.querySelector('[data-view="home"] button.action:not(:disabled)')) {
      metrics.overviewReadyMs = performance.now();
      readiness.disconnect();
    }
  });
  readiness.observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['disabled'] });
  new PerformanceObserver(list => {
    for (const entry of list.getEntries()) metrics.paint[entry.name] = entry.startTime;
  }).observe({ type: 'paint', buffered: true });
  window.__multihearProfile = () => ({
    ...metrics,
    ms: performance.now(),
    visibility: document.visibilityState,
    quality: document.querySelector('.shell')?.dataset.quality,
    renderer: document.querySelector('.shell')?.dataset.renderer ?? 'fallback',
    shown: document.querySelector('.shell')?.dataset.shown,
    style: document.querySelector('.shell')?.dataset.motion,
    dpr: devicePixelRatio,
    viewport: [innerWidth, innerHeight],
  });
})();
