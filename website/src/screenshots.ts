const base = import.meta.env.BASE_URL + "media/";
export const screenshotSizes = {
  hero: "(max-width: 760px) 86vw, min(48vw, 870px)",
  film: "(max-width: 760px) 86vw, (max-height: 740px) min(70vw, 100svh), min(72vw, 107svh, 1050px)",
  product:
    "(max-width: 760px) calc(100vw - 36px), min(1160px, calc(100vw - 128px))",
  intro:
    "(max-width: 760px) calc(100vw - 36px), (max-height: 740px) min(54vw, 77svh), min(870px, calc(77vw - 120px))",
  setup:
    "(max-width: 760px) calc(100vw - 36px), (max-height: 740px) min(50vw, 77svh), min(800px, calc(70vw - 108px))",
};

export function screenshot(name: string, sizes: string) {
  const widths = name.startsWith("setup-")
    ? [480, 740, 1480]
    : name.startsWith("intro-tr-")
      ? [600, 960, 1280]
      : name.startsWith("intro-")
        ? [600, 960, 1920]
        : [640, 1160, 2160];
  const [small, standard, high] = widths;
  return {
    src: `${base}${name}.webp`,
    srcset: `${base}${name}-${small}.webp ${small}w, ${base}${name}.webp ${standard}w, ${base}${name}-${high}.webp ${high}w`,
    sizes,
  };
}
