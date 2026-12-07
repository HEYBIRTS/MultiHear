<script lang="ts">
  let { class: className = "" }: { class?: string } = $props();
</script>

<svg
  class={"film-devices " + className}
  aria-hidden="true"
  viewBox="0 0 1100 570"
>
  <defs>
    <linearGradient id="device-case" x1="0" x2=".86" y2="1">
      <stop stop-color="#eef3ff" /><stop
        offset=".32"
        stop-color="#8299cf"
      /><stop offset=".72" stop-color="#2a3c6e" /><stop
        offset="1"
        stop-color="#677fae"
      />
    </linearGradient>
    <linearGradient id="device-screen" x2="1" y2="1">
      <stop stop-color="#19243e" /><stop
        offset=".58"
        stop-color="#1b2349"
      /><stop offset="1" stop-color="#050914" />
    </linearGradient>
    <linearGradient id="device-beam" x2="1">
      <stop stop-color="#91adff" /><stop
        offset=".46"
        stop-color="#e0eeff"
      /><stop offset="1" stop-color="#8cb6ff" />
    </linearGradient>
    <radialGradient id="device-halo">
      <stop stop-color="#83a4fc" stop-opacity=".37" /><stop
        offset="1"
        stop-color="#617bea"
        stop-opacity="0"
      />
    </radialGradient>
    <linearGradient id="ear-cup" x1="0" x2="1" y2=".35">
      <stop stop-color="#1e2c50" /><stop
        offset=".42"
        stop-color="#b2c5ed"
      /><stop offset=".75" stop-color="#4b649d" /><stop
        offset="1"
        stop-color="#222d4b"
      />
    </linearGradient>
  </defs>
  <ellipse
    class="film-halo scrub"
    cx="567"
    cy="275"
    rx="522"
    ry="221"
    fill="url(#device-halo)"
  />
  <g fill="none" stroke="#9ab5f5" stroke-opacity=".28" stroke-width="1">
    <ellipse
      cx="551"
      cy="339"
      rx="448"
      ry="99"
      transform="rotate(-11 551 339)"
    />
    <ellipse cx="566" cy="339" rx="417" ry="70" transform="rotate(8 566 339)" />
  </g>
  {#each ["M263 198 C375 198 367 269 472 276", "M264 393 C375 394 363 304 472 284", "M687 278 C759 278 756 278 844 278"] as path, i}
    <path
      class="film-route scrub"
      class:outgoing={i === 2}
      d={path}
      fill="none"
      stroke="url(#device-beam)"
      stroke-width="2.2"
      stroke-dasharray="100"
      pathLength="100"
    />
    <path
      class="film-packets scrub"
      class:outgoing={i === 2}
      d={path}
      fill="none"
      stroke="url(#device-beam)"
      stroke-width="6"
      stroke-linecap="round"
      stroke-dasharray="1 22"
      pathLength="100"
    />
  {/each}
  <g class="film-phone film-phone-a scrub">
    <rect
      x="134"
      y="89"
      width="110"
      height="212"
      rx="26"
      fill="url(#device-case)"
      stroke="#cfe0ff"
      stroke-opacity=".8"
    />
    <rect
      x="140"
      y="95"
      width="98"
      height="200"
      rx="22"
      fill="url(#device-screen)"
    />
    <path
      d="M147 249 C198 225 191 137 233 134 M148 281 C200 268 198 181 233 166"
      fill="none"
      stroke="#819ee9"
      stroke-opacity=".64"
      stroke-width="2"
    />
    <path
      d="M176 105h26m-25 180h25"
      stroke="#a9c1fd"
      stroke-width="3"
      stroke-linecap="round"
    />
    <circle
      cx="190"
      cy="196"
      r="20"
      fill="#96b0fc"
      fill-opacity=".12"
      stroke="#afc8ff"
      stroke-opacity=".56"
    />
    <path
      d="M184 195v5m6-12v16m6-10v6"
      stroke="#d6e6ff"
      stroke-width="2"
      stroke-linecap="round"
    />
  </g>
  <g class="film-phone film-phone-b scrub">
    <rect
      x="185"
      y="310"
      width="84"
      height="160"
      rx="19"
      fill="url(#device-case)"
      stroke="#d8e5ff"
      stroke-opacity=".63"
    />
    <rect
      x="190"
      y="315"
      width="74"
      height="150"
      rx="16"
      fill="url(#device-screen)"
    />
    <path
      d="M194 339c23 37 33 70 66 80m-66-59c24 34 39 66 66 76"
      fill="none"
      stroke="#86a2ef"
      stroke-opacity=".55"
      stroke-width="2"
    />
    <path
      d="M218 324h18m-17 134h17"
      stroke="#c7d6fe"
      stroke-width="2"
      stroke-linecap="round"
    />
  </g>
  <g class="film-computer scrub">
    <rect
      x="427"
      y="162"
      width="302"
      height="200"
      rx="16"
      fill="url(#device-case)"
      stroke="#e0eaff"
      stroke-opacity=".75"
    />
    <rect
      x="434"
      y="169"
      width="288"
      height="184"
      rx="11"
      fill="url(#device-screen)"
    />
    <path d="M439 189h278m-226 7v148" stroke="#91a4df" stroke-opacity=".46" />
    <path
      d="M448 206h25m-25 16h20m-20 16h24m-24 16h19"
      stroke="#b2c5ff"
      stroke-width="3"
      stroke-linecap="round"
      opacity=".52"
    />
    <rect
      x="508"
      y="215"
      width="93"
      height="24"
      rx="6"
      fill="#829cf5"
      fill-opacity=".24"
    />
    <rect
      x="508"
      y="248"
      width="93"
      height="24"
      rx="6"
      fill="#829cf5"
      fill-opacity=".18"
    />
    <rect
      x="508"
      y="281"
      width="93"
      height="24"
      rx="6"
      fill="#829cf5"
      fill-opacity=".14"
    />
    <circle
      cx="661"
      cy="261"
      r="32"
      fill="#9bb5ff"
      fill-opacity=".15"
      stroke="#92b1ff"
      stroke-opacity=".56"
    />
    <path
      d="M645 258v7m8-13v18m8-25v31m8-24v17m8-11v7"
      stroke="#e5eeff"
      stroke-width="3"
      stroke-linecap="round"
    />
    <path d="M562 362h33l8 34h-49z" fill="url(#device-case)" />
    <rect
      x="525"
      y="395"
      width="105"
      height="7"
      rx="3.5"
      fill="url(#device-case)"
    />
  </g>
  <g class="film-headset scrub">
    <path
      d="M816 293v-39a101 101 0 0 1 202 0v39"
      fill="none"
      stroke="#243255"
      stroke-width="21"
      stroke-linecap="round"
    />
    <path
      d="M815 293v-39a102 102 0 0 1 204 0v39"
      fill="none"
      stroke="url(#device-case)"
      stroke-width="11"
      stroke-linecap="round"
    />
    <path
      d="M824 239a92 92 0 0 1 186 0"
      fill="none"
      stroke="#dee8fc"
      stroke-opacity=".66"
      stroke-width="3"
    />
    <path
      d="M827 242a90 90 0 0 1 180 0"
      fill="none"
      stroke="#8398c5"
      stroke-width="8"
      stroke-linecap="round"
    />
    <rect
      x="799"
      y="272"
      width="51"
      height="87"
      rx="23"
      fill="url(#ear-cup)"
      stroke="#879fde"
    />
    <rect
      x="983"
      y="272"
      width="51"
      height="87"
      rx="23"
      fill="url(#ear-cup)"
      stroke="#879fde"
    />
    <rect
      x="831"
      y="272"
      width="25"
      height="87"
      rx="12"
      fill="#182541"
      stroke="#667daa"
    />
    <rect
      x="977"
      y="272"
      width="25"
      height="87"
      rx="12"
      fill="#182541"
      stroke="#667daa"
    />
  </g>
</svg>
