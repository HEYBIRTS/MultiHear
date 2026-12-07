export function scrollScenes() {
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");
  const scenes = Array.from(
    document.querySelectorAll<HTMLElement>("[data-scene]"),
  );
  let frame = 0;
  const active = new Set<HTMLElement>();
  const draw = () => {
    frame = 0;
    if (document.hidden || reduce.matches) return;
    if (document.documentElement.scrollTop < 100) {
      scenes[0]?.style.setProperty("--p", "0");
    }
    const height = window.innerHeight;
    for (const section of active) {
      const rect = section.getBoundingClientRect();
      const span = section.classList.contains("hero")
        ? rect.height * 0.7
        : (rect.height + height) * 0.75;
      const offset = section.classList.contains("hero")
        ? -rect.top
        : height * 0.88 - rect.top;
      section.style.setProperty(
        "--p",
        Math.min(1, Math.max(0, offset / span)).toFixed(4),
      );
    }
  };
  const request = () => {
    if (!frame && !document.hidden && !reduce.matches)
      frame = requestAnimationFrame(draw);
  };
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) active.add(entry.target as HTMLElement);
        else active.delete(entry.target as HTMLElement);
      }
      request();
    },
    { rootMargin: "10% 0px" },
  );
  scenes.forEach((scene) => observer.observe(scene));
  const preference = () => {
    if (reduce.matches)
      scenes.forEach((scene) => scene.style.removeProperty("--p"));
    request();
  };
  addEventListener("scroll", request, { passive: true });
  addEventListener("resize", request);
  document.addEventListener("visibilitychange", request);
  reduce.addEventListener("change", preference);
  return () => {
    cancelAnimationFrame(frame);
    observer.disconnect();
    removeEventListener("scroll", request);
    removeEventListener("resize", request);
    document.removeEventListener("visibilitychange", request);
    reduce.removeEventListener("change", preference);
  };
}
