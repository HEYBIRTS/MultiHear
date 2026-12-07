# MultiHear website

[English](#local-preview) · [Türkçe](#yerel-önizleme)

## Local preview

Use Node.js 22.12 or newer. From the repository root:

```sh
npm ci --prefix website
npm --prefix website run check
npm --prefix website run format:check
npm --prefix website run build
npm --prefix website run preview
```

Open the URL printed by Vite with the `/MultiHear/` path. The Turkish page lives at `/MultiHear/tr/`. Vite builds Svelte and TypeScript, then prerenders both languages into separate HTML pages. Use `npm --prefix website run dev` for editing.

The build selects public versioned GitHub releases with Windows setup assets. Dedicated updater releases are excluded. It keeps the checked-in verified snapshot if the public API is unreachable. The website only asks GitHub for a public star count after load. It uses no private GitHub or audio credentials.

Media includes application views rendered from the released frontend with synthetic device data, sanitized native onboarding captures, and Windows setup captures. The audio illustration is a visual demonstration. Original MultiHear branding and the GPLv3 website source are published in this repository. Bundled Inter and Svelte runtime notices are in [licenses](public/licenses). The website uses CSS sticky sections and one visibility-aware scroll controller. The hero, audio routing, app layers, onboarding and setup follow scroll progress. When reduced motion is enabled, the galleries and the interactive audio demo remain available in a static layout.

GitHub Pages deploys only the static `website/dist` output, using the separate [website workflow](../.github/workflows/website.yml).

## Yerel önizleme

Node.js 22.12 veya üzerini kullanın. Depo kökünde yukarıdaki komutları çalıştırın. Vite’ın yazdırdığı adresi `/MultiHear/` yoluyla açın. Türkçe sayfa `/MultiHear/tr/` konumundadır. Svelte ve TypeScript derlendikten sonra her dilin HTML sayfası ayrı üretilir. Düzenleme için `npm --prefix website run dev` komutunu kullanın.

Derleme, Windows yükleyicisi bulunan herkese açık sürümleri seçer ve güncelleme kanalı etiketlerini ayırır. GitHub API’sine erişilemezse doğrulanmış yerel sürüm verisi kullanılır. Site açıldıktan sonra yalnız herkese açık GitHub yıldız sayısını ister. Özel anahtar veya ses izni kullanılmaz.

Uygulama görsellerinde örnek cihaz adları vardır. Yerel tanıtım ve kurulum görüntüleri kişisel verilerden arındırılmıştır. Ses çizimi görsel gösterimdir. Özgün MultiHear markası ve GPLv3 site kaynak kodu bu depodadır. Inter ve Svelte çalışma zamanı bildirimleri [lisanslar](public/licenses) dizinindedir.

Sabitlenen sahneler kaydırma konumunu takip eder. Hareketi azaltma tercihinde galeriler ve ses gösterimi sabit düzende kullanılabilir.

GitHub Pages, yalnızca `website/dist` çıktısını ayrı [site iş akışı](../.github/workflows/website.yml) üzerinden yayımlar.
