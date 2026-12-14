import { readFile, writeFile, mkdir } from "node:fs/promises";
import { renderPage } from "../.prerender/entry-server.js";
const home = "https://heybirts.github.io/MultiHear/";
const dir = new URL("../dist/", import.meta.url);
const template = await readFile(new URL("index.html", dir), "utf8");
const copy = {
  en: [
    "MultiHear — Multiple devices. One headset.",
    "Listen to Bluetooth media from paired phones alongside PC audio through the same Windows headphones.",
    "multihear-brand-2026-en.png",
  ],
  tr: [
    "MultiHear — Birden fazla cihaz. Tek kulaklık.",
    "Eşleştirilmiş telefonlarınızdan Bluetooth medya sesini bilgisayar sesiyle aynı Windows kulaklığında dinleyin.",
    "multihear-brand-2026-tr.png",
  ],
};
for (const lang of ["en", "tr"]) {
  const [title, description, image] = copy[lang];
  const canonical = home + (lang === "tr" ? "tr/" : "");
  const data = JSON.stringify({
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "MultiHear",
    applicationCategory: "MultimediaApplication",
    operatingSystem: "Windows",
    url: canonical,
    inLanguage: lang,
    image: home + "media/" + image,
    description,
    offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
  });
  const metadata = [
    `<meta name="description" content="${description}">`,
    `<link rel="canonical" href="${canonical}">`,
    `<link rel="alternate" hreflang="en" href="${home}"><link rel="alternate" hreflang="tr" href="${home}tr/"><link rel="alternate" hreflang="x-default" href="${home}">`,
    `<meta property="og:title" content="${title}"><meta property="og:description" content="${description}"><meta property="og:type" content="website"><meta property="og:url" content="${canonical}"><meta property="og:locale" content="${lang === "tr" ? "tr_TR" : "en_US"}"><meta property="og:image" content="${home}media/${image}"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630">`,
    `<meta name="twitter:card" content="summary_large_image"><meta name="twitter:image" content="${home}media/${image}"><script type="application/ld+json">${data}</script>`,
  ].join("\n");
  const page = renderPage(lang);
  const html = template
    .replace('lang="en"', `lang="${lang}"`)
    .replace(/<title>.*?<\/title>/, `<title>${title}</title>`)
    .replace("<!--metadata-->", metadata)
    .replace("<!--app-->", () => page.body)
    .replace("</head>", () => page.head + "</head>");
  if (lang === "tr") await mkdir(new URL("tr/", dir), { recursive: true });
  await writeFile(
    new URL(lang === "tr" ? "tr/index.html" : "index.html", dir),
    html,
  );
}
await writeFile(
  new URL("robots.txt", dir),
  `User-agent: *\nAllow: /\nSitemap: ${home}sitemap.xml\n`,
);
await writeFile(
  new URL("sitemap.xml", dir),
  `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${[home, home + "tr/"].map((url) => "<url><loc>" + url + "</loc></url>").join("")}</urlset>`,
);
