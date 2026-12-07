<script lang="ts">
  import type { Language } from "./copy";
  let { lang, media }: { lang: Language; media: (name: string) => string } =
    $props();
  const shot = (theme: string, page: string) =>
    media(`${lang}-${theme}-${page}.webp`);
</script>

<div class="interface-board scrub" aria-hidden="true">
  <div class="film-window scrub">
    <img
      data-face="overview"
      src={shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="trust"
      src={shot("dark", "trust")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="tray"
      src={shot("dark", "tray")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="about"
      src={shot("dark", "about")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
    <img
      data-face="light"
      src={shot("light", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-lift ui-sidebar scrub">
    <img
      src={shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-lift ui-cards scrub">
    <img
      src={shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-lift ui-glass scrub">
    <img
      src={shot("dark", "overview")}
      alt=""
      width="1000"
      height="652"
      loading="lazy"
      decoding="async"
    />
  </div>
  <div class="ui-refraction scrub"></div>
</div>
