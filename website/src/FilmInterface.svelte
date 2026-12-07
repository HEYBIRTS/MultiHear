<script lang="ts">
  import type { Language } from "./copy";
  import { screenshot, screenshotSizes } from "./screenshots";
  let { lang }: { lang: Language } = $props();
  const shot = (theme: string, page: string) =>
    screenshot(`${lang}-${theme}-${page}`, screenshotSizes.film);
</script>

<div class="interface-board scrub" aria-hidden="true">
  <div class="film-window scrub">
    <img
      data-face="overview"
      {...shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="trust"
      {...shot("dark", "trust")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="tray"
      {...shot("dark", "tray")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="about"
      {...shot("dark", "about")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="light"
      {...shot("light", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-lift ui-sidebar scrub">
    <img
      {...shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-lift ui-cards scrub">
    <img
      {...shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-lift ui-glass scrub">
    <img
      {...shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-refraction scrub"></div>
</div>
