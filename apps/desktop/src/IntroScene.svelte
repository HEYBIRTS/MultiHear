<!-- MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md. -->
<script lang="ts">
  let { scene }: {
    scene: 'welcome' | 'pair' | 'mix' | 'trust' | 'tray' | 'update' | 'privacy' | 'ready' | 'highlights';
  } = $props();
</script>

{#snippet phone(x: number, y: number)}
  <g transform="translate({x} {y})">
    <rect class="pane" width="63" height="105" rx="15" />
    <path class="detail" d="M23 9h17M23 94h17" />
    <rect class="inset" x="7" y="20" width="49" height="64" rx="8" />
  </g>
{/snippet}

{#snippet monitor(x: number, y: number)}
  <g transform="translate({x} {y})">
    <rect class="pane" width="130" height="86" rx="12" />
    <rect class="inset" x="9" y="9" width="112" height="66" rx="6" />
    <path class="detail" d="M65 87v14m-21 0h42" />
  </g>
{/snippet}

{#snippet headphones(x: number, y: number)}
  <g transform="translate({x} {y})" class="symbol">
    <path d="M12 42v-8a30 30 0 0 1 60 0v8M12 39h5a8 8 0 0 1 8 8v12a8 8 0 0 1-8 8h-5a8 8 0 0 1-8-8V47a8 8 0 0 1 8-8Zm60 0h-5a8 8 0 0 0-8 8v12a8 8 0 0 0 8 8h5a8 8 0 0 0 8-8V47a8 8 0 0 0-8-8Z" />
  </g>
{/snippet}

{#snippet check(x: number, y: number)}
  <path transform="translate({x} {y})" class="symbol accent" d="m-8 0 5 5 11-11" />
{/snippet}

<svg class="intro-scene" data-scene={scene} viewBox="0 0 520 230" fill="none" focusable="false">
  <defs>
    <linearGradient id="intro-silver" x2=".85" y2="1">
      <stop class="stop-bright" /><stop offset="1" class="stop-dim" />
    </linearGradient>
    <radialGradient id="intro-light">
      <stop class="stop-bright" /><stop offset="1" class="stop-clear" />
    </radialGradient>
    <linearGradient id="intro-accent" x2="1" y2=".7">
      <stop class="stop-blue" stop-opacity=".22" /><stop offset="1" class="stop-blue" stop-opacity=".85" />
    </linearGradient>
  </defs>

  {#if scene === 'welcome'}
    <ellipse cx="260" cy="122" rx="216" ry="106" fill="url(#intro-light)" opacity=".65" />
    <g class="welcome-ribbons">
      <path class="orbit" d="M90 145c20-50 118-92 202-91s140 19 143 46c4 38-65 78-159 98S84 190 90 145Z" />
      <path class="orbit faint" d="M71 102c28-34 141-34 220-16s162 52 157 73c-8 30-89 33-184 15S56 132 71 102Z" />
      <path class="beam" d="M111 159c32 15 84 15 124 4m86-22c32-13 55-26 69-41" />
      <circle class="point" cx="112" cy="159" r="3" /><circle class="point" cx="390" cy="100" r="3" />
    </g>
    <g class="welcome-icon">
      <rect class="pane" x="194" y="44" width="132" height="132" rx="33" />
      <image href="/multihear.svg" x="200" y="50" width="120" height="120" />
    </g>
  {:else if scene === 'pair'}
    <g class="pair-phone">{@render phone(109, 62)}</g>
    <g class="pair-pc">{@render monitor(324, 70)}</g>
    <path class="orbit" stroke-dasharray="3 7" d="M173 115h151" />
    <circle class="pair-ring orbit" cx="250" cy="115" r="62" />
    <circle class="pair-ring ring-outer orbit faint" cx="250" cy="115" r="85" />
    <circle class="pane" cx="250" cy="115" r="39" />
    <path class="symbol accent" d="M248 88v54l17-14-31-26m0 26 31-26-17-14" />
    <circle class="point" cx="178" cy="115" r="3" /><circle class="point" cx="321" cy="115" r="3" />
  {:else if scene === 'mix'}
    <g transform="translate(63 14) scale(.63)">{@render phone(0, 0)}</g>
    <g transform="translate(41 134) scale(.7)">{@render monitor(0, 0)}</g>
    <path class="flow" d="M106 48h29c28 0 28 50 63 50h54m-118 65h15c28 0 31-35 57-35h46m57-15h67" />
    <path class="flow-signal" pathLength="100" d="M106 48h29c28 0 28 50 63 50h54m-118 65h15c28 0 31-35 57-35h46m57-15h67" />
    <circle class="pane" cx="281" cy="113" r="32" />
    <path class="wave symbol accent" d="M264 113h5l4-10 5 21 5-25 5 21 4-7h6" />
    <circle class="pane" cx="424" cy="113" r="52" />
    <g transform="translate(393 87) scale(.74)">{@render headphones(0, 0)}</g>
  {:else if scene === 'trust'}
    <path class="orbit faint" d="M114 173H76V55h72m274 77h41v46h-61" />
    <g class="trust-back">
      <rect class="pane" x="105" y="36" width="250" height="55" rx="17" />
      <rect class="inset" x="120" y="49" width="28" height="28" rx="8" />
      <path class="detail" d="M161 57h78m-78 11h45" />
    </g>
    <g class="trust-middle">
      <rect class="pane" x="135" y="89" width="250" height="55" rx="17" />
      <rect class="inset" x="150" y="103" width="28" height="28" rx="8" />
      <path class="detail" d="M191 109h78m-78 11h45" />
    </g>
    <g class="trust-front">
      <rect class="pane" x="165" y="142" width="250" height="55" rx="17" />
      <rect class="inset" x="179" y="155" width="28" height="28" rx="8" />
      <path class="detail" d="M220 163h82m-82 11h46" />
      <circle class="inset" cx="383" cy="170" r="16" />
      {@render check(383, 170)}
    </g>
  {:else if scene === 'tray'}
    <rect class="pane" x="86" y="27" width="348" height="169" rx="22" />
    <path class="orbit faint" d="M86 157h348" />
    <g class="tray-window">
      <rect class="pane" x="147" y="47" width="172" height="99" rx="12" />
      <path class="detail" d="M148 68h170m-26-12h4m8-2 4 4m0-4-4 4M170 88h57m-57 15h90m-90 15h66" />
      <image href="/multihear.svg" x="261" y="86" width="40" height="40" />
    </g>
    <g class="tray-live">
      <rect class="inset" x="315" y="165" width="103" height="22" rx="11" />
      <path class="detail" d="m328 177 4-4 4 4m54-3h13m-13 5h8" />
      <image href="/multihear.svg" x="344" y="164" width="24" height="24" />
      <circle class="point" cx="376" cy="176" r="3" />
    </g>
    <path class="orbit" stroke-dasharray="3 5" d="M346 105c32 4 36 26 22 49" />
  {:else if scene === 'update'}
    <rect class="pane" x="125" y="52" width="248" height="116" rx="20" opacity=".45" transform="rotate(-10 249 110)" />
    <g class="update-sheet">
      <rect class="pane" x="148" y="53" width="251" height="133" rx="22" />
      <image href="/multihear.svg" x="170" y="69" width="51" height="51" />
      <path class="detail" d="M234 87h91m-91 15h57" />
      <rect class="inset" x="171" y="141" width="170" height="9" rx="4.5" />
      <rect class="update-fill" x="171" y="141" width="141" height="9" rx="4.5" fill="url(#intro-accent)" />
      <circle class="pane" cx="367" cy="143" r="17" />
      <g class="update-verified">{@render check(367, 143)}</g>
    </g>
  {:else if scene === 'privacy'}
    <circle class="orbit faint" cx="260" cy="112" r="94" />
    <path class="orbit" stroke-dasharray="3 6" d="M117 91h37l32 21m145-1h47l29 23" />
    <ellipse class="privacy-glow" cx="260" cy="112" rx="86" ry="92" fill="url(#intro-light)" />
    <path class="pane" d="M260 35c19 13 41 20 65 24v52c0 32-22 62-65 83-43-21-65-51-65-83V59c24-4 46-11 65-24Z" />
    <rect class="inset" x="240" y="99" width="40" height="33" rx="8" />
    <path class="symbol accent" d="M248 99V88a12 12 0 0 1 24 0v11m-12 12v8" />
    <rect class="pane" x="68" y="76" width="63" height="31" rx="15.5" />
    <circle class="inset" cx="114" cy="91" r="10" />
    <rect class="pane" x="393" y="109" width="51" height="56" rx="11" />
    <path class="detail" d="M404 125h28m-28 11h21m-21 11h16" />
  {:else if scene === 'ready'}
    <ellipse class="orbit" cx="260" cy="147" rx="191" ry="57" />
    <ellipse class="orbit faint" cx="260" cy="146" rx="153" ry="46" />
    <path class="flow" d="M135 121c29 35 76 41 105 27m41 0c27 12 69 3 104-29M260 132v-35" />
    <g class="ready-left" transform="translate(91 80) scale(.8)">{@render phone(0, 0)}</g>
    <g class="ready-top" transform="translate(207 22) scale(.81)">{@render monitor(0, 0)}</g>
    <g class="ready-right">
      <circle class="pane" cx="412" cy="110" r="43" />
      <g transform="translate(386 88) scale(.62)">{@render headphones(0, 0)}</g>
    </g>
    <g class="ready-center">
      <circle class="pane" cx="260" cy="150" r="41" />
      <image href="/multihear.svg" x="229" y="119" width="62" height="62" />
    </g>
  {:else}
    <ellipse cx="260" cy="115" rx="196" ry="104" fill="url(#intro-light)" />
    <rect class="pane" x="170" y="46" width="180" height="138" rx="28" />
    <image href="/multihear.svg" x="213" y="68" width="94" height="94" />
    <circle class="pane" cx="350" cy="57" r="22" />{@render check(350, 57)}
  {/if}
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .pane { fill: url(#intro-silver); stroke: light-dark(#fff, #dedede75); stroke-width: 1.3; }
  .inset { fill: light-dark(#29292912, #ffffff14); stroke: var(--rule); stroke-width: 1; }
  .stop-bright { stop-color: light-dark(#fff, #aaaaaa75); }
  .stop-dim { stop-color: light-dark(#d1d1d1cf, #4d4d4deb); }
  .stop-clear { stop-color: transparent; }
  .stop-blue { stop-color: light-dark(#376bc2, #9cc0ff); }
  .orbit, .detail { stroke: var(--accent); stroke-opacity: .48; stroke-width: 1.35; }
  .detail, .symbol { stroke-linecap: round; stroke-linejoin: round; }
  .symbol { stroke: var(--ink); stroke-width: 3; }
  .accent, .flow-signal { stroke: light-dark(#335d9f, #a3c2f4); }
  .faint { opacity: .47; }
  .beam, .flow { stroke: url(#intro-accent); stroke-width: 2.4; stroke-linecap: round; }
  .point { fill: light-dark(#3d63a4, #bbd1f6); }
  .welcome-icon { animation: float-in 1150ms var(--ease) both; }
  .welcome-ribbons { animation: drift 1300ms var(--ease) both; }
  .pair-phone { animation: approach-left 720ms var(--spring) both; }
  .pair-pc { animation: approach-right 720ms var(--spring) both; }
  .pair-ring { transform-origin: 250px 115px; animation: radiate 920ms var(--ease) both; }
  .ring-outer { animation-delay: 130ms; }
  .flow-signal { stroke-width: 3; stroke-linecap: round; stroke-dasharray: 13 87; opacity: 0; animation: signal 1180ms 100ms var(--ease) both; }
  .wave { transform-origin: 281px 113px; animation: waveform 850ms 180ms var(--ease) both; }
  .trust-back, .trust-middle, .trust-front { animation: card-in 620ms var(--ease) both; }
  .trust-middle { animation-delay: 95ms; }
  .trust-front { animation-delay: 180ms; }
  .tray-window { transform-origin: 355px 176px; animation: dock 1300ms var(--ease) both; }
  .tray-live { transform-origin: 366px 176px; animation: receive 690ms 600ms var(--ease) both; }
  .update-sheet { transform-origin: 273px 120px; animation: turn 780ms var(--ease) both; }
  .update-fill { transform-origin: 171px 145px; animation: fill-progress 860ms 180ms var(--ease) both; }
  .update-verified { animation: card-in 430ms 690ms var(--ease) both; }
  .privacy-glow { animation: glow 1300ms var(--ease) both; }
  .ready-left { animation: assemble-left 790ms var(--spring) both; }
  .ready-top { animation: assemble-top 790ms 80ms var(--spring) both; }
  .ready-right { animation: assemble-right 790ms 120ms var(--spring) both; }
  .ready-center { transform-origin: 260px 150px; animation: float-in 930ms 85ms var(--spring) both; }
  :global([data-opaque="true"]) .pane { fill: var(--solid); stroke: var(--accent); }
  :global([data-opaque="true"]) .privacy-glow { display: none; }
  :global([data-quality="low"]) svg :is(g,circle,path,rect,ellipse) { animation: none; }

  @keyframes float-in { from { opacity: .3; translate: 0 16px; } 67% { translate: 0 -5px; } to { opacity: 1; translate: 0; } }
  @keyframes drift { from { opacity: 0; translate: -18px 6px; } to { opacity: 1; translate: 0; } }
  @keyframes approach-left { from { opacity: .55; translate: -40px 6px; } to { opacity: 1; translate: 0; } }
  @keyframes approach-right { from { opacity: .55; translate: 36px -5px; } to { opacity: 1; translate: 0; } }
  @keyframes radiate { from { opacity: 0; scale: .55; } 55% { opacity: .86; } to { opacity: .55; scale: 1; } }
  @keyframes signal { from { stroke-dashoffset: 100; opacity: 1; } 78% { opacity: .9; } to { stroke-dashoffset: 0; opacity: 0; } }
  @keyframes waveform { 0%, 100% { scale: 1; } 36% { scale: 1 1.28; } 64% { scale: 1 .74; } }
  @keyframes card-in { from { opacity: 0; translate: -24px 7px; } to { opacity: 1; translate: 0; } }
  @keyframes dock { 0%, 25% { opacity: 1; scale: 1; } to { opacity: .22; scale: .38; } }
  @keyframes receive { from { scale: .86; opacity: .55; } 55% { scale: 1.09; } to { scale: 1; opacity: 1; } }
  @keyframes turn { from { rotate: -8deg; translate: -12px -10px; } to { rotate: 0deg; translate: 0; } }
  @keyframes fill-progress { from { scale: .03 1; } to { scale: 1; } }
  @keyframes glow { from { opacity: .22; } 50% { opacity: .75; } to { opacity: .42; } }
  @keyframes assemble-left { from { opacity: 0; translate: -37px 10px; } to { opacity: 1; translate: 0; } }
  @keyframes assemble-top { from { opacity: 0; translate: 0 -22px; } to { opacity: 1; translate: 0; } }
  @keyframes assemble-right { from { opacity: 0; translate: 30px 10px; } to { opacity: 1; translate: 0; } }
</style>
