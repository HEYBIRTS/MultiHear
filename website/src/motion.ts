import { clamp, layout, resolve, timelines } from "./timing";

type MotionUpdate = (section: HTMLElement, beat: number | null) => void;

export function scrollScenes(update: MotionUpdate) {
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");
  const mobile = matchMedia("(max-width: 760px)");
  const scenes = Array.from(
    document.querySelectorAll<HTMLElement>("[data-scene]"),
  );
  // The app stage is 100svh, which stays stable as mobile browser bars move.
  const viewportStage = document.querySelector<HTMLElement>(
    '[data-timeline="app"] > .interface-stage',
  );
  const site = document.querySelector(".site");
  const active = new Set<HTMLElement>();
  const beats = new Map<HTMLElement, ReturnType<typeof layout>>();
  const last = new Map<HTMLElement, number>();
  let frame = 0;

  function draw() {
    frame = 0;
    if (document.hidden || reduce.matches) return;
    const viewport = window.innerHeight;
    const values = [...active].map(
      (section) => [section, section.getBoundingClientRect()] as const,
    );
    for (const [section, rect] of values) {
      const story = beats.get(section);
      const location = story
        ? Math.max(0, -rect.top)
        : clamp((viewport * 0.7 - rect.top) / (rect.height + viewport * 0.7));
      if (last.get(section) === location) continue;
      last.set(section, location);
      const sample = story ? resolve(story, location) : null;
      section.style.setProperty(
        "--p",
        (sample?.progress ?? location).toFixed(5),
      );
      if (!sample) continue;
      if (section.dataset.beat !== sample.current.id) {
        section.dataset.beat = sample.current.id;
        section.dataset.stage = String(sample.index);
        if (sample.current.surface)
          section.dataset.surface = sample.current.surface;
        update(section, sample.index);
      }
      section.style.setProperty("--caption", sample.title.toFixed(4));
      section.style.setProperty("--drift", sample.drift.toFixed(4));
      section.style.setProperty("--cover", sample.cover.toFixed(4));
      section.style.setProperty("--arrival", sample.entrance.toFixed(4));
      section.style.setProperty("--departure", sample.exit.toFixed(4));
    }
  }
  function request() {
    if (!frame && !document.hidden && !reduce.matches)
      frame = requestAnimationFrame(draw);
  }
  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      const section = entry.target as HTMLElement;
      if (entry.isIntersecting) active.add(section);
      else {
        active.delete(section);
        last.delete(section);
        delete section.dataset.beat;
        update(section, null);
      }
    }
    request();
  });
  const pinSize = new ResizeObserver((entries) => {
    for (const entry of entries) {
      const parent = entry.target.parentElement;
      if (parent && beats.has(parent)) {
        parent.style.setProperty(
          "--pin-height",
          (entry.borderBoxSize?.[0]?.blockSize ??
            (entry.target as HTMLElement).offsetHeight) + "px",
        );
      }
    }
    request();
  });

  function calibrate() {
    last.clear();
    const height = mobile.matches
      ? viewportStage?.clientHeight || window.innerHeight
      : window.innerHeight;
    for (const section of scenes) {
      const timeline = timelines[section.dataset.timeline ?? ""];
      if (!timeline) continue;
      const stage = section.firstElementChild;
      if (reduce.matches) {
        section.style.removeProperty("--travel");
        section.style.removeProperty("--pin-height");
        continue;
      }
      const sized = layout(timeline, mobile.matches, height);
      beats.set(section, sized);
      section.style.setProperty(
        "--travel",
        sized.reduce((sum, item) => sum + item.distance, 0) + "px",
      );
      if (stage) pinSize.observe(stage);
    }
    request();
  }
  function preference() {
    site?.classList.toggle("motion-ready", !reduce.matches);
    if (reduce.matches) {
      pinSize.disconnect();
      cancelAnimationFrame(frame);
      frame = 0;
      for (const section of scenes) {
        section.style.removeProperty("--p");
        delete section.dataset.beat;
        update(section, null);
      }
    }
    calibrate();
  }
  function visibility() {
    if (document.hidden) {
      cancelAnimationFrame(frame);
      frame = 0;
    } else request();
  }
  preference();
  scenes.forEach((scene) => observer.observe(scene));
  addEventListener("scroll", request, { passive: true });
  addEventListener("resize", calibrate);
  document.addEventListener("visibilitychange", visibility);
  reduce.addEventListener("change", preference);
  return () => {
    cancelAnimationFrame(frame);
    observer.disconnect();
    pinSize.disconnect();
    removeEventListener("scroll", request);
    removeEventListener("resize", calibrate);
    document.removeEventListener("visibilitychange", visibility);
    reduce.removeEventListener("change", preference);
    site?.classList.remove("motion-ready");
  };
}
