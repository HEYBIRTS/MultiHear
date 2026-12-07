type MotionUpdate = (section: HTMLElement, progress: number | null) => void;

export function scrollScenes(update: MotionUpdate) {
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");
  const scenes = Array.from(
    document.querySelectorAll<HTMLElement>("[data-scene]"),
  );
  const site = document.querySelector(".site");
  const active = new Set<HTMLElement>();
  const last = new Map<HTMLElement, number>();
  let frame = 0;

  function draw() {
    frame = 0;
    if (document.hidden || reduce.matches) return;
    const viewport = window.innerHeight;
    const values = [...active].map((section) => {
      const rect = section.getBoundingClientRect();
      const span = Math.max(
        1,
        section.hasAttribute("data-pin")
          ? rect.height - viewport
          : rect.height + viewport * 0.7,
      );
      const shift = section.hasAttribute("data-pin")
        ? -rect.top
        : viewport * 0.7 - rect.top;
      return [
        section,
        Math.round(Math.min(1, Math.max(0, shift / span)) * 10000) / 10000,
      ] as const;
    });
    for (const [section, progress] of values) {
      if (last.get(section) === progress) continue;
      last.set(section, progress);
      section.style.setProperty("--p", String(progress));
      update(section, progress);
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
        update(section, null);
      }
    }
    request();
  });
  function preference() {
    site?.classList.toggle("motion-ready", !reduce.matches);
    last.clear();
    if (reduce.matches) {
      cancelAnimationFrame(frame);
      frame = 0;
      for (const section of scenes) {
        section.style.removeProperty("--p");
        update(section, null);
      }
    } else request();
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
  addEventListener("resize", request);
  document.addEventListener("visibilitychange", visibility);
  reduce.addEventListener("change", preference);
  return () => {
    cancelAnimationFrame(frame);
    observer.disconnect();
    removeEventListener("scroll", request);
    removeEventListener("resize", request);
    document.removeEventListener("visibilitychange", visibility);
    reduce.removeEventListener("change", preference);
    site?.classList.remove("motion-ready");
  };
}
