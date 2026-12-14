<script lang="ts">
  import { onMount } from "svelte";
  import { copy, type Language } from "./copy";
  import { scrollScenes } from "./motion";
  import releaseSnapshot from "./release.json";
  import FilmDevices from "./FilmDevices.svelte";
  import { screenshot, screenshotSizes } from "./screenshots";
  import FilmInterface from "./FilmInterface.svelte";
  type Theme = "dark" | "light";
  let { lang, initialTheme }: { lang: Language; initialTheme?: Theme } =
    $props();
  const base = import.meta.env.BASE_URL;
  const media = (name: string) => base + "media/" + name;
  const repo = "https://github.com/HEYBIRTS/MultiHear";
  const docs = repo + "/blob/main/";
  const t = $derived(copy[lang]);
  const support = $derived(lang === "tr" ? "docs/FAQ.tr.md" : "docs/FAQ.md");
  const sections = [
    "overview",
    "features",
    "design",
    "performance",
    "downloads",
  ];
  const release = releaseSnapshot.current;
  const stable = releaseSnapshot.stable as { url: string } | null;
  const asset = (expr: RegExp) =>
    release.assets.find((item) => expr.test(item.name));
  const setup = asset(/^MultiHear[ .]Setup\.exe$/i);
  const downloadLinks = [
    setup,
    asset(/Portable\.exe$/i),
    asset(/_x64-setup\.exe$/i),
    asset(/-Source\.zip$/),
    asset(/^SHA256SUMS\.txt$/),
  ];
  let page = $state(0);
  let appearance = $state<"dark" | "light">("dark");
  let pickedTheme = $state<Theme>();
  const siteTheme = $derived(pickedTheme ?? initialTheme ?? "dark");
  const heroSources = $derived({
    dark: screenshot(`${lang}-dark-overview`, screenshotSizes.hero),
    light: screenshot(`${lang}-light-overview`, screenshotSizes.hero),
  });
  const panels = ["overview", "trust", "tray", "about"];
  let coffeeArt: SVGSVGElement;
  let supportVisible = $state(false);
  let productPreview: HTMLElement;
  let productReady = $state(false);
  const productSource = $derived(
    screenshot(
      `${lang}-${appearance}-${panels[page]}`,
      screenshotSizes.product,
    ),
  );
  const productFallback = $derived(
    screenshot(`${lang}-dark-overview`, screenshotSizes.product),
  );
  let zoom = $state(false);
  let scene = $state(0);
  let installer = $state(0);
  let sceneManual = $state(false);
  let installerManual = $state(false);
  const cinema = $derived(
    lang === "tr"
      ? {
          hero: [
            "Cihazlar yakınlaşır.",
            "Bluetooth ile bağlanır.",
            "Sesler aynı çıkışta buluşur.",
            "Tek kulaklıkta buluşur.",
          ],
          app: [
            "MultiHear’a yakından bakın.",
            "Arayüzün katmanları.",
            "Güvenilen cihazlar.",
            "Tepsi ayarları.",
            "Hakkında ve güncellemeler.",
            "Aydınlık görünüm.",
          ],
          inspect: "Ekran görüntülerini incele",
          cutouts: "Gerçek uygulama görüntülerinden ayrılan katmanlar",
          audio: "Telefon ve bilgisayar sesi aynı Windows çıkışına ulaşır.",
        }
      : {
          hero: [
            "Bring your devices closer.",
            "Connect over Bluetooth.",
            "Listen through one output.",
            "It all comes together.",
          ],
          app: [
            "A closer look at MultiHear.",
            "The interface, in layers.",
            "Trusted devices.",
            "Tray settings.",
            "About and updates.",
            "Into the light.",
          ],
          inspect: "Browse screenshots",
          cutouts: "Layers cut from real application screenshots",
          audio: "Phone and PC audio reach the same Windows output.",
        },
  );
  function browseScene(index: number) {
    sceneManual = true;
    scene = index;
  }
  function browseInstaller(index: number) {
    installerManual = true;
    installer = index;
  }
  let selected = $state([true, true, true]);
  let stars = $state<number | null>(null);
  const sceneNames = [
    "welcome",
    "pair",
    "mix",
    "trust",
    "tray",
    "update",
    "privacy",
    "ready",
  ];
  const setupShots = {
    en: ["english-welcome", "english-maintenance", "english-complete-removal"],
    tr: [
      "turkish-light-welcome",
      "turkish-maintenance",
      "turkish-complete-removal",
    ],
  };

  function pickLanguage(value: Language) {
    try {
      localStorage.setItem("multihear-language", value);
    } catch {
      /* Language links work without storage. */
    }
  }
  function turnTheme() {
    pickedTheme = siteTheme === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = pickedTheme;
    try {
      localStorage.setItem("multihear-site-theme", pickedTheme);
    } catch {
      /* Theme still switches for this visit. */
    }
  }
  function select(index: number) {
    selected = selected.map((value, i) => (i === index ? !value : value));
  }
  function followLight(event: PointerEvent) {
    if (
      event.pointerType !== "mouse" ||
      matchMedia("(prefers-reduced-motion: reduce)").matches
    )
      return;
    const area = event.currentTarget as HTMLElement;
    const rect = area.getBoundingClientRect();
    area.style.setProperty(
      "--mx",
      (((event.clientX - rect.left) / rect.width) * 100).toFixed(1) + "%",
    );
    area.style.setProperty(
      "--my",
      (((event.clientY - rect.top) / rect.height) * 100).toFixed(1) + "%",
    );
  }
  onMount(() => {
    const coffeeObserver = new IntersectionObserver(([entry]) => {
      supportVisible = entry.isIntersecting && !document.hidden;
    });
    coffeeObserver.observe(coffeeArt);
    const suspendCoffee = () => {
      supportVisible =
        !document.hidden &&
        coffeeArt.getBoundingClientRect().top < innerHeight &&
        coffeeArt.getBoundingClientRect().bottom > 0;
    };
    document.addEventListener("visibilitychange", suspendCoffee);
    const request = new AbortController();
    void fetch("https://api.github.com/repos/HEYBIRTS/MultiHear", {
      signal: request.signal,
    })
      .then((response) => (response.ok ? response.json() : null))
      .then((value) => {
        if (
          Number.isInteger(value?.stargazers_count) &&
          value.stargazers_count >= 0
        )
          stars = value.stargazers_count;
      })
      .catch(() => {});
    const stopMotion = scrollScenes((section, beat) => {
      if (section.dataset.timeline === "intro") {
        if (beat === null) sceneManual = false;
        else if (!sceneManual) scene = beat;
      }
      if (section.dataset.timeline === "setup") {
        if (beat === null) installerManual = false;
        else if (!installerManual) installer = beat;
      }
    });
    // Wait for the pinned layout before offering this offscreen image to the browser.
    const productObserver = new IntersectionObserver(
      ([entry], observer) => {
        if (!entry.isIntersecting) return;
        productReady = true;
        observer.disconnect();
      },
      { rootMargin: "800px 0px" },
    );
    productObserver.observe(productPreview);
    return () => {
      coffeeObserver.disconnect();
      document.removeEventListener("visibilitychange", suspendCoffee);
      request.abort();
      stopMotion();
      productObserver.disconnect();
    };
  });
</script>

{#snippet icon(name: string)}
  <svg
    viewBox="0 0 48 48"
    fill="none"
    stroke="currentColor"
    stroke-width="1.65"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    {#if name === "phone"}<rect
        x="14"
        y="5"
        width="20"
        height="38"
        rx="5"
      /><path d="M21 10h6m-5 28h4" />
    {:else if name === "pc"}<rect
        x="5"
        y="9"
        width="38"
        height="25"
        rx="3"
      /><path d="M14 40h20m-10-6v6" />
    {:else if name === "headset"}<path
        d="M9 27v-5a15 15 0 0 1 30 0v5M9 25h4a4 4 0 0 1 4 4v6a4 4 0 0 1-4 4h-2a4 4 0 0 1-4-4v-6a4 4 0 0 1 2-4Zm30 0h-4a4 4 0 0 0-4 4v6a4 4 0 0 0 4 4h2a4 4 0 0 0 4-4v-6a4 4 0 0 0-2-4Z"
      />
    {:else}<path
        d="M6 22v4m6-9v14m6-20v26m6-18v10m6-18v26m6-20v14m6-9v4"
      />{/if}
  </svg>
{/snippet}

<div class="site" data-theme={siteTheme}>
  <a class="skip" href="#content">{t.skip}</a>
  <header class="navigation">
    <a class="wordmark" href="#overview" aria-label="MultiHear"
      ><img
        class="brand-lockup brand-lockup-silver"
        src={media("multihear-logo-dark.svg")}
        alt=""
        width="126"
        height="17"
      />
      <img
        class="brand-lockup brand-lockup-graphite"
        src={media("multihear-logo-light.svg")}
        alt=""
        width="126"
        height="17"
      /></a
    >
    <nav aria-label={lang === "tr" ? "Ana gezinme" : "Main navigation"}>
      {#each sections as id, i}<a href={"#" + id}>{t.nav[i]}</a>{/each}
      <a href={repo}>GitHub ↗</a>
    </nav>
    <details class="mobile-menu">
      <summary aria-label={lang === "tr" ? "Gezinme menüsü" : "Navigation menu"}
        >☰</summary
      >
      <div>
        {#each sections as id, i}<a
            href={"#" + id}
            onclick={(event) =>
              event.currentTarget.closest("details")?.removeAttribute("open")}
            >{t.nav[i]}</a
          >{/each}<a href={repo}>GitHub ↗</a>
      </div>
    </details>
    <div class="nav-tools">
      <div class="language" aria-label={t.lang}>
        <a
          href={base}
          hreflang="en"
          lang="en"
          aria-current={lang === "en" ? "page" : undefined}
          onclick={() => pickLanguage("en")}>EN</a
        >
        <a
          href={base + "tr/"}
          hreflang="tr"
          lang="tr"
          aria-current={lang === "tr" ? "page" : undefined}
          onclick={() => pickLanguage("tr")}>TR</a
        >
      </div>
      <button
        class="theme"
        aria-label={t.theme}
        aria-pressed={siteTheme === "light"}
        onclick={turnTheme}>{siteTheme === "dark" ? "☼" : "◐"}</button
      >
    </div>
  </header>
  <main id="content" tabindex="-1">
    <section id="overview" class="hero" data-scene data-timeline="hero">
      <div class="hero-sticky">
        <div class="hero-aura" aria-hidden="true"></div>
        <div class="hero-copy wrap">
          <p class="kicker"><span></span>{t.intro}</p>
          <h1>{t.headline[0]}<br /><em>{t.headline[1]}</em></h1>
          <p class="lead">{t.hero}</p>
          <div class="actions">
            <a class="pill primary" href={setup?.url || "#downloads"}
              >{t.download}<span aria-hidden="true">↓</span></a
            ><a class="pill subtle" href={repo}
              >{t.github}<span aria-hidden="true">↗</span></a
            >
          </div>
          <a class="version" href={release.url}
            >{release.tag}
            {release.beta ? t.beta : t.stable} <span aria-hidden="true">·</span> Windows
            x64</a
          >
        </div>
        <div class="hero-art" aria-hidden="true">
          <div class="arc arc-one"></div>
          <div class="arc arc-two"></div>
          <div class="hero-display">
            <img
              {...initialTheme ? heroSources[siteTheme] : {}}
              data-hero-sources={JSON.stringify(heroSources)}
              alt=""
              width="1000"
              height="652"
              fetchpriority="high"
            />
            {@html `<noscript><img alt="" width="1000" height="652" src="${heroSources.dark.src}" srcset="${heroSources.dark.srcset}" sizes="${heroSources.dark.sizes}"></noscript>`}
          </div>
          <div class="float phone">{@render icon("phone")}</div>
          <div class="float headphone">{@render icon("headset")}</div>
          <div class="float waves">{@render icon("wave")}</div>
        </div>
        <div class="hero-film cinematic scrub" aria-hidden="true">
          <FilmDevices />
          <div class="hero-film-lines">
            {#each cinema.hero as line, i}<p
                class={"hero-line scrub line-" + i}
              >
                {line}
              </p>{/each}
          </div>
        </div>
        <a class="scroll-cue" href="#features"
          ><span aria-hidden="true">↓</span>{t.discover}</a
        >
      </div>
    </section>

    <section
      id="features"
      class="demo section"
      data-scene
      data-timeline="audio"
    >
      <div class="wrap demo-inner">
        <p class="kicker"><span></span>{t.demoLabel}</p>
        <div class="chapter-heading">
          <h2>{t.demoTitle}</h2>
          <p>{t.demoBody}</p>
        </div>
        <div class="signal-console">
          <div class="signals">
            <svg
              viewBox="0 0 920 340"
              preserveAspectRatio="none"
              aria-hidden="true"
            >
              <defs
                ><linearGradient id="signal" x1="0" x2="1"
                  ><stop stop-color="#b7deff" stop-opacity=".8" /><stop
                    offset="1"
                    stop-color="#4277ff"
                  /></linearGradient
                ></defs
              >
              {#each ["M214 67 C380 67 370 170 500 170 H775", "M214 170 H775", "M214 273 C380 273 370 170 500 170 H775"] as d, i}
                <path class="path-base" {d} /><path
                  class:muted={!selected[i]}
                  class="path-signal"
                  {d}
                  pathLength="100"
                  style:--shift={i * 19 + "px"}
                /><path
                  class="signal-energy scrub"
                  class:muted={!selected[i]}
                  {d}
                  pathLength="100"
                />
              {/each}
              <circle class="junction-ring scrub" cx="505" cy="170" r="16" />
              <circle class="junction" cx="505" cy="170" r="6" />
            </svg>
            <div class="signal-sources">
              {#each t.devices.slice(0, 3) as device, i}
                <button
                  class="signal-source"
                  aria-pressed={selected[i]}
                  onclick={() => select(i)}
                  ><span class="device-icon"
                    >{@render icon(i === 2 ? "pc" : "phone")}</span
                  ><span
                    >{device}<small>{selected[i] ? t.on : t.off}</small></span
                  ></button
                >
              {/each}
            </div>
            <div class="signal-output">
              <span>{@render icon("headset")}</span><strong
                >{t.devices[3]}</strong
              >
            </div>
          </div>
        </div>
        <p class="demo-outro scrub" aria-hidden="true">{cinema.audio}</p>
      </div>
    </section>

    <div class="interface-track cinematic" data-scene data-timeline="app">
      <div class="interface-stage">
        <div class="wrap interface-header">
          <p class="kicker"><span></span>{t.previewLabel}</p>
          <a class="text-link" href="#app-details">{cinema.inspect} ↓</a>
        </div>
        <div class="interface-titles" aria-hidden="true">
          {#each cinema.app as line, i}<p
              class={"interface-title scrub title-" + i}
            >
              {line}
            </p>{/each}
        </div>
        <FilmInterface {lang} />
        <p class="interface-credit scrub">{cinema.cutouts}</p>
      </div>
    </div>
    <section id="app-details" class="product section" data-scene>
      <div class="wrap">
        <p class="kicker"><span></span>{t.previewLabel}</p>
        <div class="chapter-heading">
          <h2>{t.previewTitle}</h2>
          <p>{t.previewBody}</p>
        </div>
        <div class="preview-controls">
          <div class="segments" role="group" aria-label={t.previewLabel}>
            {#each t.panels as label, i}<button
                aria-pressed={page === i}
                onclick={() => {
                  page = i;
                  zoom = false;
                }}>{label}</button
              >{/each}
          </div>
          <div class="segments compact" role="group" aria-label={t.theme}>
            {#each ["dark", "light"] as value}<button
                aria-pressed={appearance === value}
                onclick={() => {
                  appearance = value === "dark" ? "dark" : "light";
                  zoom = false;
                }}>{value === "dark" ? t.dark : t.light}</button
              >{/each}
          </div>
        </div>
        <figure class="product-shot" class:zoom bind:this={productPreview}>
          {#key page + appearance}
            <img
              {...productReady ? productSource : {}}
              alt={t.screenshot + ": " + t.panels[page]}
              width="1000"
              height="652"
              loading="lazy"
            />
          {/key}
          {@html `<noscript><img alt="MultiHear" width="1000" height="652" loading="lazy" src="${productFallback.src}" srcset="${productFallback.srcset}" sizes="${productFallback.sizes}"></noscript>`}
          <button
            class="shot-zoom"
            aria-pressed={zoom}
            onclick={() => {
              zoom = !zoom;
            }}
            aria-label={zoom ? t.unzoom : t.zoom}>{zoom ? "−" : "+"}</button
          >
        </figure>
        <p class="shot-note" aria-live="polite">{t.details[page]}</p>
      </div>
    </section>

    <section id="design" class="glass-chapter section" data-scene>
      <div class="wrap glass-layout">
        <div>
          <p class="kicker"><span></span>{t.glassLabel}</p>
          <h2>{t.glassTitle}</h2>
          <p class="lead">{t.glassBody}</p>
        </div>
        <div
          class="glass-art"
          role="img"
          aria-label={lang === "tr"
            ? "MultiHear cam katmanları"
            : "MultiHear glass layers"}
          onpointermove={followLight}
        >
          <div class="fluid fluid-one"></div>
          <div class="fluid fluid-two"></div>
          <div class="glass-tile tile-back"></div>
          <div class="glass-tile tile-front">
            <img
              src={media("multihear.svg")}
              alt=""
              width="102"
              height="102"
              loading="lazy"
            />
          </div>
        </div>
      </div>
    </section>

    <section class="onboarding section" data-scene data-timeline="intro">
      <div class="wrap gallery-inner">
        <p class="kicker"><span></span>{t.introLabel}</p>
        <div class="chapter-heading">
          <h2>{t.introTitle}</h2>
          <p>{t.introBody}</p>
        </div>
        <div class="onboarding-layout">
          <div class="scene-list" role="group" aria-label={t.introLabel}>
            {#each t.scenes as label, i}<button
                aria-pressed={scene === i}
                onclick={() => {
                  browseScene(i);
                }}
                ><small>{String(i + 1).padStart(2, "0")}</small>{label}</button
              >{/each}
          </div>
          <figure
            class={"scene-shot scene-" + scene}
            class:manual={sceneManual}
          >
            <div class="gallery-images">
              {#each sceneNames as name, i}
                <img
                  {...screenshot(
                    `intro-${lang}-${i + 1}-${name}`,
                    screenshotSizes.intro,
                  )}
                  class:chosen={scene === i}
                  alt={t.scenes[i]}
                  aria-hidden={scene !== i}
                  width="800"
                  height={lang === "tr" ? 675 : 521}
                  loading="lazy"
                  decoding="async"
                />
              {/each}
            </div>
            <figcaption>
              <span>{t.scenes[scene]}</span><span class="scene-nav"
                ><button
                  aria-label={t.previous}
                  onclick={() => {
                    browseScene((scene + 7) % 8);
                  }}>←</button
                ><button
                  aria-label={t.next}
                  onclick={() => {
                    browseScene((scene + 1) % 8);
                  }}>→</button
                ></span
              >
            </figcaption>
          </figure>
        </div>
      </div>
    </section>

    <section id="performance" class="architecture section">
      <div class="wrap architecture-layout">
        <div>
          <p class="kicker"><span></span>{t.perfLabel}</p>
          <h2>{t.perfTitle}</h2>
          <p class="lead">{t.perfBody}</p>
          <ul>
            {#each t.perfPoints as point}<li>{point}</li>{/each}
          </ul>
          <a class="text-link" href={docs + "QA_REPORT.md"}>{t.qa} ↗</a>
        </div>
        <div class="measurement">
          <span class="metric"
            >{lang === "tr" ? "19,49" : "19.49"}<small> MiB</small></span
          >
          <p>{t.perfMeasure}</p>
          <div class="metric-wave" aria-hidden="true">
            {@render icon("wave")}
          </div>
        </div>
      </div>
    </section>

    <section class="installer section" data-scene data-timeline="setup">
      <div class="wrap gallery-inner">
        <p class="kicker"><span></span>{t.setupLabel}</p>
        <div class="chapter-heading">
          <h2>{t.setupTitle}</h2>
          <p>{t.setupBody}</p>
        </div>
        <div class="installer-layout">
          <div class="installer-steps">
            <div class="scene-list" role="group" aria-label={t.setupLabel}>
              {#each t.setupTabs as label, i}<button
                  aria-pressed={installer === i}
                  onclick={() => {
                    browseInstaller(i);
                  }}><small>0{i + 1}</small>{label}</button
                >{/each}
            </div>
            <p>{t.setupDetails[installer]}</p>
            <a class="text-link" href={media("multihear-trailer.mp4")}
              >{lang === "tr" ? "15 saniyelik tanıtım" : "15-second trailer"} ↗</a
            >
            <a class="text-link" href={media("setup-motion.mp4")}>{t.film} ↗</a>
          </div>
          <figure class="installer-shot" class:manual={installerManual}>
            <div class="gallery-images">
              {#each setupShots[lang] as shot, i}
                <img
                  {...screenshot("setup-" + shot, screenshotSizes.setup)}
                  class:chosen={installer === i}
                  alt={t.setupTabs[i] + " • MultiHear Setup"}
                  aria-hidden={installer !== i}
                  width="740"
                  height={[415, 454, 492][i]}
                  loading="lazy"
                  decoding="async"
                />
              {/each}
            </div>
          </figure>
        </div>
      </div>
    </section>

    <section class="privacy section">
      <div class="wrap privacy-layout">
        <div>
          <p class="kicker"><span></span>{t.openLabel}</p>
          <h2>{t.openTitle}</h2>
        </div>
        <div>
          <p class="lead">{t.openBody}</p>
          <div class="inline-links">
            <a class="text-link" href={docs + "LICENSE-EXCEPTION.md"}
              >{t.license} ↗</a
            ><a
              class="text-link"
              href={docs + "README" + (lang === "tr" ? ".tr" : "") + ".md"}
              >{t.privacy} ↗</a
            >
          </div>
        </div>
      </div>
    </section>

    <section id="downloads" class="download-section section">
      <div class="wrap download-layout">
        <div>
          <p class="kicker"><span></span>{t.downloadLabel}</p>
          <h2>{t.downloadTitle}</h2>
          <p class="release-chip">
            {release.tag}
            {release.beta ? t.beta : t.stable} · Windows x64
          </p>
          {#if stable && release.beta}<p>
              <a class="text-link" href={stable.url}>{t.stable} ↗</a>
            </p>{:else if release.beta}<p>{t.noStable}</p>{/if}
        </div>
        <div class="download-options">
          {#each t.downloads as label, i}
            {#if i === 5 || downloadLinks[i]}
              <a
                class:featured={i === 0}
                href={i === 5 ? release.url : downloadLinks[i]?.url}
                ><span
                  >{label}{#if i === 0}<small>{t.recommended}</small>{/if}</span
                >
                <span class="asset-meta"
                  >{#if downloadLinks[i] && i < 3}{(
                      downloadLinks[i]!.bytes / 1048576
                    ).toFixed(1)} MiB{/if}<span aria-hidden="true"
                    >{i === 5 ? "↗" : "↓"}</span
                  ></span
                ></a
              >
            {/if}
          {/each}
        </div>
        <details class="smart">
          <summary>{t.smartTitle}</summary>
          <p>{t.smartBody}</p>
          <a
            class="text-link"
            href="https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation"
            >{t.smartDocs} ↗</a
          >
        </details>
      </div>
    </section>
    <section class="faq section">
      <div class="wrap faq-layout">
        <div>
          <h2>{t.faqTitle}</h2>
          <a class="text-link" href={docs + support}>{t.faqLink} ↗</a>
        </div>
        <div>
          {#each t.faq as [question, answer]}<details>
              <summary>{question}</summary>
              <p>{answer}</p>
            </details>{/each}
        </div>
      </div>
    </section>
    <section class="support-section section">
      <div class="wrap support-layout">
        <svg
          class="coffee-art"
          class:brewing={supportVisible}
          bind:this={coffeeArt}
          viewBox="0 0 220 180"
          fill="none"
          aria-hidden="true"
        >
          <ellipse
            cx="102"
            cy="151"
            rx="76"
            ry="9"
            fill="currentColor"
            opacity=".07"
          />
          <path
            d="M48 68h106v40a43 43 0 0 1-43 43H91a43 43 0 0 1-43-43Z"
            fill="currentColor"
            opacity=".1"
          />
          <path
            d="M48 68h106v40a43 43 0 0 1-43 43H91a43 43 0 0 1-43-43ZM154 77h13a22 22 0 0 1 0 44h-16M35 151h136"
            stroke="currentColor"
            stroke-width="2.5"
          />
          <g
            class="coffee-steam"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            opacity=".55"
            ><path
              d="M80 48c-15-17 14-22 0-39M105 48c-15-17 14-22 0-39M130 48c-15-17 14-22 0-39"
            /></g
          >
        </svg>
        <div>
          <h2>
            {lang === "tr" ? "MultiHear’a destek ol" : "Support MultiHear"}
          </h2>
          <p class="lead">
            {lang === "tr"
              ? "MultiHear ücretsiz ve açık kaynaklıdır. Projenin geliştirilmesine ve bakımına bir kahveyle destek olabilirsiniz. Destek tamamen gönüllüdür; tüm özellikler herkesin kullanımına açıktır."
              : "MultiHear is free and open source. A coffee helps support its development and maintenance. Contributions are entirely optional, and every feature remains available to everyone."}
          </p>
          <a class="pill subtle" href="https://buymeacoffee.com/heybirts"
            >{lang === "tr" ? "Bana bir kahve ısmarla" : "Buy me a coffee"} ↗</a
          >
        </div>
      </div>
    </section>
  </main>
  <footer>
    <div class="wrap footer-inner">
      <a class="wordmark" href="#overview" aria-label="MultiHear"
        ><img
          class="brand-lockup brand-lockup-silver"
          src={media("multihear-logo-dark.svg")}
          alt=""
          width="126"
          height="17"
        />
        <img
          class="brand-lockup brand-lockup-graphite"
          src={media("multihear-logo-light.svg")}
          alt=""
          width="126"
          height="17"
        /></a
      >
      <div>
        {#each ["", "/releases", "/issues", "/discussions"] as path, i}<a
            href={repo + path}>{t.footer[i]}</a
          >{/each}<a href="https://buymeacoffee.com/heybirts"
          >{lang === "tr" ? "Destek ol" : "Support"}</a
        >{#if stars !== null}<a
            class="stars"
            href={repo + "/stargazers"}
            aria-label={t.stars + ": " + stars}
            >☆ {new Intl.NumberFormat(lang).format(stars)}</a
          >{/if}
      </div>
    </div>
  </footer>
</div>
