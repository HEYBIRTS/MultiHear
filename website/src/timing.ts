// Distances in CSS pixels at a 900 px tall desktop or an approximately 800 px phone.
const defaultPhases = { enter: 0.15, settle: 0.6, exit: 0.85 };
type Beat = {
  id: string;
  // End of this beat in the normalized CSS keyframes. Tune pacing with distances.
  end: number;
  desktop: number;
  mobile: number;
  surface?: string;
  phases?: Partial<typeof defaultPhases>;
};
const beat = (
  id: string,
  end: number,
  desktop: number,
  mobile: number,
  surface?: string,
): Beat => ({ id, end, desktop, mobile, surface });
export const timelines: Record<string, Beat[]> = {
  hero: [
    beat("opening", 0.17, 350, 215),
    beat("arrival", 0.4, 470, 295),
    beat("bluetooth", 0.57, 460, 270),
    beat("convergence", 0.79, 490, 285),
    { ...beat("listening", 1, 475, 265), phases: { settle: 0.55 } },
  ],
  audio: [
    beat("sources", 0.3, 290, 165),
    beat("travel", 0.67, 355, 220),
    beat("output", 1, 295, 175),
  ],
  app: [
    beat("overview", 0.13, 375, 220, "overview"),
    beat("layers", 0.32, 490, 290, "overview"),
    beat("trust", 0.48, 400, 235, "trust"),
    beat("tray", 0.64, 390, 225, "tray"),
    beat("about", 0.81, 400, 235, "about"),
    beat("light", 1, 460, 255, "light"),
  ],
  intro: [
    "welcome",
    "pair",
    "mix",
    "trust",
    "tray",
    "update",
    "privacy",
    "ready",
  ].map((id, i) =>
    beat(
      id,
      (i + 1) / 8,
      i === 0 || i === 7 ? 205 : 248,
      i === 0 || i === 7 ? 127 : 151,
    ),
  ),
  setup: [
    beat("install", 1 / 3, 302, 172),
    beat("maintenance", 2 / 3, 345, 198),
    beat("removal", 1, 305, 176),
  ],
};
export const clamp = (value: number) => Math.min(1, Math.max(0, value));

function ease(value: number) {
  const x = clamp(value);
  return x * x * (3 - 2 * x);
}

export function layout(beats: Beat[], mobile: boolean, viewport: number) {
  const scale = Math.max(0.85, Math.min(1.1, viewport / (mobile ? 800 : 900)));
  return beats.map((item) => ({
    ...item,
    distance: Math.round((mobile ? item.mobile : item.desktop) * scale),
  }));
}

export function resolve(beats: ReturnType<typeof layout>, travelled: number) {
  let position = Math.max(0, travelled);
  let index = 0;
  while (index < beats.length - 1 && position >= beats[index].distance) {
    position -= beats[index].distance;
    index++;
  }
  const current = beats[index];
  const previous = beats[index - 1];
  const next = beats[index + 1];
  const local = clamp(position / current.distance);
  const phases = { ...defaultPhases, ...current.phases };
  const enter = ease(local / phases.enter);
  const exit = ease((local - phases.exit) / (1 - phases.exit));
  // Transforms have room to settle, while the visible beat stays under native scroll control.
  const main = ease((local - phases.enter) / (phases.settle - phases.enter));
  const hold = clamp((local - phases.settle) / (phases.exit - phases.settle));
  const amount = enter * 0.12 + main * 0.64 + hold * 0.1 + exit * 0.14;
  const from = previous?.end ?? 0;
  const screenCover = Math.max(
    previous && previous.surface !== current.surface ? 1 - enter : 0,
    next && next.surface !== current.surface ? exit : 0,
  );
  return {
    index,
    current,
    progress: from + (current.end - from) * amount,
    title: (previous ? enter : 1) * (next ? 1 - exit : 1),
    entrance: previous ? 1 - enter : 0,
    exit: next ? exit : 0,
    cover: current.surface ? screenCover : 0,
    drift: (previous ? 1 - enter : 0) - (next ? exit : 0),
  };
}
