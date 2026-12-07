// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
import { fieldSource, glassSource, maxSurfaces, vertexSource } from './glassShaders';
import type { VisualQuality } from './native';

export interface GlassOptions {
  quality: VisualQuality;
  dark: boolean;
  ambient: boolean;
  motion: boolean;
  visible: boolean;
  inactive: boolean;
  battery: boolean;
  solid: boolean;
}

const profiles = {
  ultra: { scale: 1.4, optics: 1, ambientInterval: 23 },
  high: { scale: 1, optics: .74, ambientInterval: 33 },
  balanced: { scale: .69, optics: .40, ambientInterval: 50 },
};

const materials: Record<string, number> = {
  frost: .55, group: .72, control: 1.05, capsule: 1.32, lens: 1.55,
};

function program(gl: WebGL2RenderingContext, fragment: string) {
  function compile(kind: number, source: string) {
    const shader = gl.createShader(kind)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
      const reason = gl.getShaderInfoLog(shader);
      gl.deleteShader(shader);
      throw new Error(reason ?? 'Shader compilation failed');
    }
    return shader;
  }

  const vertex = compile(gl.VERTEX_SHADER, vertexSource);
  let pixel: WebGLShader | undefined;
  try {
    pixel = compile(gl.FRAGMENT_SHADER, fragment);
    const linked = gl.createProgram()!;
    gl.attachShader(linked, vertex);
    gl.attachShader(linked, pixel);
    gl.linkProgram(linked);
    if (!gl.getProgramParameter(linked, gl.LINK_STATUS)) {
      const reason = gl.getProgramInfoLog(linked);
      gl.deleteProgram(linked);
      throw new Error(reason ?? 'Shader linking failed');
    }
    return linked;
  } finally {
    gl.deleteShader(vertex);
    if (pixel) gl.deleteShader(pixel);
  }
}

function createPipeline(canvas: HTMLCanvasElement) {
  const gl = canvas.getContext('webgl2', {
    alpha: false, depth: false, stencil: false, antialias: false,
    powerPreference: 'low-power', failIfMajorPerformanceCaveat: true,
  });
  if (!gl) return null;

  const field = program(gl, fieldSource);
  let glass: WebGLProgram;
  try {
    glass = program(gl, glassSource);
  } catch (error) {
    gl.deleteProgram(field);
    throw error;
  }
  const texture = gl.createTexture();
  const framebuffer = gl.createFramebuffer();
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
  const fieldUniforms = {
    aspect: gl.getUniformLocation(field, 'aspect'),
    clock: gl.getUniformLocation(field, 'clock'),
  };
  const glassUniforms = {
    viewport: gl.getUniformLocation(glass, 'viewport'),
    dark: gl.getUniformLocation(glass, 'dark'),
    optics: gl.getUniformLocation(glass, 'optics'),
    pointer: gl.getUniformLocation(glass, 'pointer'),
    pressed: gl.getUniformLocation(glass, 'pressed'),
    count: gl.getUniformLocation(glass, 'count'),
    boxes: gl.getUniformLocation(glass, 'boxes[0]'),
    materials: gl.getUniformLocation(glass, 'surfaces[0]'),
    clips: gl.getUniformLocation(glass, 'clips[0]'),
  };

  let fieldWidth = 0, fieldHeight = 0;
  let previousClock = -1;
  return {
    draw(width: number, height: number, scale: number, clock: number, theme: number,
      optics: number, pointer: number[], pressed: number, boxes: Float32Array,
      properties: Float32Array, clips: Float32Array, count: number) {
      const pixels = Math.min(scale * Math.min(devicePixelRatio, 1.65),
        Math.sqrt(1_550_000 / (width * height)));
      const w = Math.max(1, Math.round(width * pixels)), h = Math.max(1, Math.round(height * pixels));
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
      }
      const nextWidth = Math.max(1, Math.round(w * .34));
      const nextHeight = Math.max(1, Math.round(h * .34));
      gl.bindTexture(gl.TEXTURE_2D, texture);
      if (fieldWidth !== nextWidth || fieldHeight !== nextHeight) {
        fieldWidth = nextWidth;
        fieldHeight = nextHeight;
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, fieldWidth, fieldHeight, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
        previousClock = -1;
      }
      if (previousClock !== clock) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
        gl.viewport(0, 0, fieldWidth, fieldHeight);
        gl.useProgram(field);
        gl.uniform1f(fieldUniforms.aspect, width / height);
        gl.uniform1f(fieldUniforms.clock, clock);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        previousClock = clock;
      }
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, w, h);
      gl.useProgram(glass);
      gl.uniform2f(glassUniforms.viewport, width, height);
      gl.uniform1f(glassUniforms.dark, theme);
      gl.uniform1f(glassUniforms.optics, optics);
      gl.uniform2f(glassUniforms.pointer, pointer[0], pointer[1]);
      gl.uniform1f(glassUniforms.pressed, pressed);
      gl.uniform1i(glassUniforms.count, count);
      if (count) {
        gl.uniform4fv(glassUniforms.boxes, boxes, 0, count * 4);
        gl.uniform4fv(glassUniforms.materials, properties, 0, count * 4);
        gl.uniform4fv(glassUniforms.clips, clips, 0, count * 4);
      }
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
    dispose() {
      gl.useProgram(null);
      gl.deleteVertexArray(vao);
      gl.deleteFramebuffer(framebuffer);
      gl.deleteTexture(texture);
      gl.deleteProgram(field);
      gl.deleteProgram(glass);
    },
  };
}

export function mountGlass(host: HTMLElement, canvas: HTMLCanvasElement, initial: GlassOptions) {
  let options = initial;
  let pipeline: ReturnType<typeof createPipeline> = null;
  let unavailable = false;
  let frame = 0, wake = 0, last = 0, clock = 0, theme = Number(initial.dark);
  let width = 0, height = 0, count = 0, dirty = true, navDirty = true;
  let trackingMotion = false;
  let pressed = false, pressure = 0;
  const cursor = [-1800, -1800], target = [...cursor];
  const boxes = new Float32Array(maxSurfaces * 4);
  const properties = new Float32Array(maxSurfaces * 4);
  const clips = new Float32Array(maxSurfaces * 4);
  let painted = new Set<HTMLElement>();
  let sliding: HTMLElement | null = null;
  let slidingIndex = -1;

  function profile() {
    if (options.solid || options.quality === 'low' || options.quality === 'off') return null;
    return options.battery || options.inactive ? profiles.balanced : profiles[options.quality];
  }

  function schedule() {
    window.clearTimeout(wake);
    wake = 0;
    if (!frame && options.visible && !document.hidden && !unavailable && profile()) {
      frame = requestAnimationFrame(render);
    }
  }

  function scheduleDrift(interval: number) {
    // Queue close to the next due frame. Input and geometry can wake the renderer sooner.
    const delay = last + interval - performance.now() - 8;
    if (delay > 0) wake = window.setTimeout(schedule, delay);
    else schedule();
  }

  function stop() {
    window.clearTimeout(wake);
    cancelAnimationFrame(frame);
    wake = frame = last = 0;
  }

  function releasePipeline() {
    if (!pipeline) return;
    pipeline.dispose();
    pipeline = null;
    canvas.width = canvas.height = 1;
  }

  function writeBox(rect: DOMRect, index: number, hostRect?: DOMRect) {
    boxes[index * 4] = rect.x + rect.width * .5 - (hostRect?.x ?? 0);
    boxes[index * 4 + 1] = rect.y + rect.height * .5 - (hostRect?.y ?? 0);
    boxes[index * 4 + 2] = Math.max(.1, rect.width * .5);
    boxes[index * 4 + 3] = Math.max(.1, rect.height * .5);
  }

  function geometry() {
    dirty = false;
    const bounds = host.getBoundingClientRect();
    width = bounds.width;
    height = bounds.height;
    count = 0;
    slidingIndex = -1;
    const main = host.querySelector('main');
    const scrollPort = main?.getBoundingClientRect();
    const nextPainted = new Set<HTMLElement>();
    const opacity = new Map<Element, number>();
    function ancestorsOpacity(element: Element | null): number {
      if (!element || element === host) return 1;
      const cached = opacity.get(element);
      if (cached !== undefined) return cached;
      const value = Number(getComputedStyle(element).opacity) * ancestorsOpacity(element.parentElement);
      opacity.set(element, value);
      return value;
    }
    const layers: HTMLElement[][] = [[], [], [], []];
    for (const element of host.querySelectorAll<HTMLElement>('[data-glass]')) {
      const layer = element.closest(':popover-open,:modal') ? 3 : element.closest('[data-leaving]') ? 1 : main?.contains(element) ? 2 : 0;
      layers[layer].push(element);
    }
    for (const [layer, surfaces] of layers.entries()) {
      for (const element of surfaces) {
        if (count >= maxSurfaces) break;
        if (element.closest('details:not([open])')) continue;
        const kind = materials[element.dataset.glass ?? ''];
        const rect = element.getBoundingClientRect();
        const clip = layer === 1 || layer === 2 ? scrollPort ?? bounds : bounds;
        if (!kind || !rect.width || !rect.height ||
          rect.bottom <= clip.top || rect.top >= clip.bottom || rect.right <= clip.left || rect.left >= clip.right) continue;
        const style = getComputedStyle(element);
        if (style.visibility !== 'visible') continue;
        writeBox(rect, count, bounds);
        const radius = parseFloat(style.borderTopLeftRadius) * rect.width / Math.max(1, element.offsetWidth);
        const alpha = Number(style.opacity) * (layer === 3 ? 1 : ancestorsOpacity(element.parentElement));
        properties.set([Math.min(radius || 0, rect.height / 2, rect.width / 2), kind, alpha, layer], count * 4);
        clips.set([clip.left - bounds.left, clip.top - bounds.top, clip.right - bounds.left, clip.bottom - bounds.top], count * 4);
        nextPainted.add(element);
        if (element.dataset.sliding !== undefined) {
          sliding = element;
          slidingIndex = count;
        }
        count++;
      }
    }
    for (const element of painted) {
      if (!nextPainted.has(element)) delete element.dataset.glassReady;
    }
    return nextPainted;
  }

  function movingSurfaces() {
    return host.getAnimations({ subtree: true }).some(animation => {
      if (animation.playState !== 'running' && !animation.pending) return false;
      const target = (animation.effect as KeyframeEffect | null)?.target;
      return target instanceof Element && target.matches('.page,.section,.intro-visual,[data-glass]') &&
        (!(animation instanceof CSSTransition) || ['transform', 'scale', 'translate', 'opacity'].includes(animation.transitionProperty));
    });
  }

  function render(now: number) {
    frame = 0;
    const preset = profile();
    if (!preset || !options.visible || document.hidden || unavailable) return;
    if (dirty || trackingMotion) {
      const moving = options.motion && movingSurfaces();
      dirty ||= moving || trackingMotion;
      trackingMotion = moving;
    }
    const drifting = options.ambient && options.motion;
    const toTheme = Number(options.dark);
    const changing = dirty || navDirty || Math.abs(theme - toTheme) > .002 ||
      Math.abs(pressure - Number(pressed)) > .005 ||
      Math.hypot(cursor[0] - target[0], cursor[1] - target[1]) > .5;
    const interval = options.battery || options.inactive ? 67 : preset.ambientInterval;
    // Pointer and layout updates follow the display. Slow ambient drift needs fewer GPU submissions.
    if (!changing && last && now - last < interval) {
      if (drifting) scheduleDrift(interval);
      return;
    }
    if (!pipeline) {
      try { pipeline = createPipeline(canvas); } catch (error) { console.warn('MultiHear glass', error); }
      if (!pipeline) {
        unavailable = true;
        host.dataset.renderer = 'fallback';
        return;
      }
    }
    const nextPainted = dirty ? geometry() : undefined;
    if (!nextPainted && navDirty && slidingIndex >= 0 && sliding) writeBox(sliding.getBoundingClientRect(), slidingIndex);
    navDirty = false;
    if (width < 1 || height < 1) return;
    const elapsed = last ? Math.min((now - last) / 1000, .25) : 1 / 120;
    const dt = Math.min(elapsed, .05);
    last = now;
    if (drifting) clock += elapsed * (options.battery || options.inactive ? .40 : options.quality === 'balanced' ? .62 : 1);
    const inertia = options.motion ? 1 - Math.exp(-dt * 19) : 1;
    theme += (toTheme - theme) * (options.motion ? 1 - Math.exp(-dt * 11) : 1);
    for (let axis = 0; axis < 2; axis++) cursor[axis] += (target[axis] - cursor[axis]) * inertia;
    pressure += (Number(pressed) - pressure) * inertia;
    pipeline.draw(width, height, preset.scale, clock, theme, preset.optics, cursor, pressure,
      boxes, properties, clips, count);
    if (nextPainted) {
      for (const element of nextPainted) {
        if (!painted.has(element)) element.dataset.glassReady = '';
      }
      painted = nextPainted;
    }
    if (host.dataset.renderer !== 'shader') host.dataset.renderer = 'shader';
    if (trackingMotion || Math.abs(theme - toTheme) > .002 || Math.abs(pressure - Number(pressed)) > .005 ||
      Math.hypot(cursor[0] - target[0], cursor[1] - target[1]) > .5) schedule();
    else if (drifting) scheduleDrift(interval);
    else last = 0;
  }

  function invalidate() { dirty = true; schedule(); }
  const motionChanged = (event: Event) => {
    if (event.target instanceof Element && event.target.matches('.page,.section,.intro-visual,[data-glass]')) invalidate();
  };
  const motionEvents = ['animationstart', 'animationend', 'animationcancel', 'transitionrun', 'transitionend', 'transitioncancel'];
  const resize = new ResizeObserver(invalidate);
  resize.observe(host);
  const mutation = new MutationObserver(invalidate);
  mutation.observe(host, { subtree: true, childList: true, characterData: true,
    attributes: true, attributeFilter: ['data-open', 'data-leaving'] });
  const move = (event: PointerEvent) => {
    if (!options.motion || options.inactive || !profile()) return;
    target[0] = event.clientX;
    target[1] = event.clientY;
    schedule();
  };
  const leave = () => { target[0] = -1800; target[1] = -1800; pressed = false; schedule(); };
  const down = (event: PointerEvent) => { if (options.motion) { pressed = true; move(event); } };
  const up = () => { pressed = false; schedule(); };
  const lost = (event: Event) => {
    event.preventDefault();
    stop();
    pipeline = null;
    unavailable = true;
    host.dataset.renderer = 'fallback';
  };
  const restored = () => { unavailable = false; invalidate(); };
  const visibility = () => {
    if (document.hidden) stop();
    else invalidate();
  };
  host.addEventListener('pointermove', move);
  host.addEventListener('pointerleave', leave);
  host.addEventListener('pointerdown', down);
  window.addEventListener('pointerup', up);
  window.addEventListener('pointercancel', up);
  host.addEventListener('scroll', invalidate, true);
  host.addEventListener('toggle', invalidate, true);
  for (const event of motionEvents) host.addEventListener(event, motionChanged);
  document.addEventListener('visibilitychange', visibility);
  canvas.addEventListener('webglcontextlost', lost);
  canvas.addEventListener('webglcontextrestored', restored);
  schedule();

  return {
    update(next: GlassOptions) {
      options = next;
      const activeProfile = profile();
      if (!options.visible || !activeProfile) stop();
      if (!activeProfile) {
        host.dataset.renderer = 'fallback';
        releasePipeline();
      }
      invalidate();
    },
    moveSelection() { navDirty = true; schedule(); },
    dispose() {
      stop();
      releasePipeline();
      resize.disconnect();
      mutation.disconnect();
      host.removeEventListener('pointermove', move);
      host.removeEventListener('pointerleave', leave);
      host.removeEventListener('pointerdown', down);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('pointercancel', up);
      host.removeEventListener('scroll', invalidate, true);
      host.removeEventListener('toggle', invalidate, true);
      for (const event of motionEvents) host.removeEventListener(event, motionChanged);
      document.removeEventListener('visibilitychange', visibility);
      canvas.removeEventListener('webglcontextlost', lost);
      canvas.removeEventListener('webglcontextrestored', restored);
    },
  };
}
