<p align="center"><a href="https://heybirts.github.io/MultiHear/tr/"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/svg/multihear-logo-dark.svg">
  <img src="brand/svg/multihear-logo-light.svg" width="390" alt="MultiHear">
</picture></a></p>

<p align="center"><strong>Birden fazla cihaz. Tek kulaklık.</strong></p>
<p align="center">
  <a href="https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.3/MultiHear.Setup.exe"><strong>Windows için indir</strong></a> ·
  <a href="https://heybirts.github.io/MultiHear/tr/"><strong>Resmî web sitesi</strong></a> ·
  <a href="https://github.com/HEYBIRTS/MultiHear/releases">Tüm sürümler</a> ·
  <a href="README.md">English</a>
</p>

<p align="center"><a href="https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.3/MultiHear.Setup.exe"><img src="https://img.shields.io/badge/Windows%20için%20indir-Windows%20x64-40569a?style=for-the-badge" alt="Windows için indir"></a> <a href="https://heybirts.github.io/MultiHear/tr/"><img src="https://img.shields.io/badge/Resmî%20web%20sitesi-MultiHear-40569a?style=for-the-badge" alt="Resmî web sitesi"></a></p>

<p align="center">
  <a href="https://github.com/HEYBIRTS/MultiHear/releases"><img src="https://img.shields.io/github/v/release/HEYBIRTS/MultiHear?include_prereleases&filter=v%2A&sort=semver&color=40569a&labelColor=242936" alt="Yayımlanan sürüm"></a>
  <a href="https://github.com/HEYBIRTS/MultiHear/actions/workflows/windows.yml"><img src="https://github.com/HEYBIRTS/MultiHear/actions/workflows/windows.yml/badge.svg?branch=main&event=push" alt="Windows CI"></a>
  <a href="docs/FAQ.tr.md#uyumluluk"><img src="https://img.shields.io/badge/Windows-x64-40569a?labelColor=242936" alt="Windows x64"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FHEYBIRTS%2FMultiHear%2Fmain%2Fapps%2Fdesktop%2Fpackage.json&query=%24.license&label=license" alt="GPL-3.0-only"></a>
</p>

<p align="center">
  <a href="https://buymeacoffee.com/heybirts"><img src="https://img.shields.io/badge/Bana%20bir%20kahve%20%C4%B1smarla-40569a?style=for-the-badge&logo=buymeacoffee&logoColor=ffffff" alt="Bana bir kahve ısmarla"></a>
</p>

<p align="center">
  <a href="https://github.com/HEYBIRTS/MultiHear/releases"><img src="https://img.shields.io/github/downloads/HEYBIRTS/MultiHear/total?style=flat&color=40569a&labelColor=242936" alt="Downloads"></a>
  <a href="https://github.com/HEYBIRTS/MultiHear/stargazers"><img src="https://img.shields.io/github/stars/HEYBIRTS/MultiHear?style=flat&color=40569a&labelColor=242936" alt="Stars"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-native?style=flat&color=40569a&labelColor=242936" alt="Rust"></a>
  <a href="https://v2.tauri.app/"><img src="https://img.shields.io/badge/Tauri-2?style=flat&color=40569a&labelColor=242936" alt="Tauri"></a>
</p>

İndirme rozeti, tüm GitHub sürümlerindeki tüm ek dosyaların indirmelerini toplar. Tekil kullanıcı veya kurulum sayısını göstermez.

MultiHear, eşleştirilmiş telefonlardan Bluetooth medya sesi alır. Telefon ve bilgisayar sesini zaten kullandığınız Windows ses çıkışından birlikte dinleyebilirsiniz.

![Bluetooth kaynağı bağlı MultiHear geliştirme önizlemesi](website/public/media/tr-dark-overview-2160.webp)

Görseller [geliştirme derlemesini](docs/release-notes/0.2.0-beta.2.md) gösterir. İndirme bağlantıları yayımlanan betaya gider. [15 saniyelik tanıtım](https://heybirts.github.io/MultiHear/media/multihear-trailer.mp4) · [GIF önizlemesi](docs/media/multihear-preview.gif)

## Başlangıç

1. Resmî [v0.1.0 Windows beta sürümünden](https://github.com/HEYBIRTS/MultiHear/releases/tag/v0.2.0-beta.3) **MultiHear Setup.exe** dosyasını indirip çalıştırın. [Taşınabilir EXE](https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.3/MultiHear.Portable.exe) ve [geleneksel NSIS yükleyicisi](https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.3/MultiHear_0.2.0-beta.3_x64-setup.exe) de sunulur.
2. **Windows Ayarları → Bluetooth ve cihazlar** üzerinden telefonunuzu eşleştirin. MultiHear’ı açın ve telefonun yanındaki **Bağlan** düğmesini seçin.
3. Telefonda medya oynatın. Gerekirse telefonun ses çıkışı olarak bilgisayarı seçin. Bilgisayar sesini aynı Windows çıkışından oynatın.

**Windows SmartScreen:** v0.1.0 EXE dosyalarında Authenticode imzası yoktur. Windows, bilinmeyen yayımcı veya itibar uyarısı gösterebilir. Dosyayı resmî sürümden indirin ve çalıştırmadan önce SHA-256 değerini karşılaştırın. Yönetilen bilgisayarlar uygulamayı engelleyebilir. Tauri güncelleme imzası güncelleme içeriğini doğrular. Windows yayımcı imzası ayrı bir doğrulamadır. [Doğrulama adımları](docs/FAQ.tr.md#windows-smartscreen-ve-sağlama-toplamları) · [Microsoft SmartScreen kılavuzu](https://learn.microsoft.com/tr-tr/windows/apps/package-and-deploy/smartscreen-reputation)

## Neler yapabilirsiniz?

Oyun oynarken telefonunuzdaki müziği de dinleyin. Bilgisayar ve telefon sesini aynı kulaklıkta birleştirin veya uyumlu iki telefonu aynı çıkışa bağlayın. Dinlemeye sistem tepsisinde devam edebilirsiniz.

![MultiHear Bluetooth ses akışı](docs/media/audio-flow-tr.svg)

- Uyumlu eşleştirilmiş telefonları bağlayın, güvendiğiniz kaynakları işaretleyin ve otomatik yeniden bağlantıya izin verin.
- Pencereyi kapattıktan sonra Windows sistem tepsisinden dinlemeye devam edin. Varsayılan davranış WebView2’yi kapatır. Alıcıyı durdurmak için tepsiden **MultiHear’dan çık** komutunu seçin.
- Sekiz tanıtım sahnesini, açık ve koyu temaları, grafik seçeneklerini keşfedin. Özel yükleyici onarım, yeniden kurulum ve standart veya tam kaldırma sunar.

| İlk açılış | Windows kurulumu |
| --- | --- |
| ![Türkçe karşılama sahnesi](website/public/media/intro-tr-1-welcome-1280.webp) | ![MultiHear Türkçe kurulum aracı](website/public/media/setup-turkish-light-welcome-1480.webp) |

## Liquid Glass · Açık ve koyu görünüm

| Koyu | Açık |
| --- | --- |
| ![MultiHear dark](website/public/media/tr-dark-overview-2160.webp) | ![MultiHear light](website/public/media/tr-light-overview-2160.webp) |

[Kurulum animasyonu](website/public/media/setup-motion.mp4) · [Sekiz tanıtım sahnesini keşfedin](https://heybirts.github.io/MultiHear/tr/#app-details)

## Uyumluluk ve yardım

Windows 11 x64, Intel Wireless Bluetooth ve Realtek kablolu ses çıkışıyla fiziksel olarak test edildi. Bir denemede eşleşmiş iki telefon aynı çıkışta eşzamanlı çaldı. Başka bir denemede telefon ve bilgisayar sesi birlikte doğrulandı. Windows 10 2004 ve üzeri hedeflenir. Windows 10 fiziksel doğrulaması henüz yapılmadı. Masaüstü penceresi için WebView2 Evergreen gerekir. Arama, mikrofon aktarımı ve kaynak başına bağımsız yönlendirme kullanılamaz. [SSS ve uyumluluk tablosu](docs/FAQ.tr.md) · [QA raporu](QA_REPORT.md) · [Sorun bildir](https://github.com/HEYBIRTS/MultiHear/issues/new/choose)

## MultiHear’a destek ol

MultiHear ücretsiz ve açık kaynaklıdır. Uygulamayı beğendiyseniz bana bir kahve ısmarlayarak projenin geliştirilmesine ve bakımına destek olabilirsiniz. Destek tamamen gönüllüdür; hiçbir özellik ödeme yapmanızı gerektirmez. Teşekkürler!

[☕ Bana bir kahve ısmarla](https://buymeacoffee.com/heybirts)

## Proje ve geliştirme

Yerel Rust alıcısı, korumalı bir yerel adlandırılmış kanal üzerinden haberleşir. Tauri/Svelte arayüzü WebView2 ile açılır. Hesap veya bulutta ses işleme gerekmez. Yeni kurulumlar imzalı Beta akışını otomatik denetler. İndirme ve kurulum isteğe bağlıdır. GitHub üzerinden gerçek yükseltmenin doğrulanması için daha yeni imzalı bir beta gerekir. [Mimari](docs/windows-audio.md) · [Güncellemeler](docs/updates.tr.md) · [Yol haritası](docs/ROADMAP.md#türkçe)

<details>
<summary>Windows’ta derleme</summary>

Windows x64, Rust 1.100.1, Windows SDK içeren Visual Studio C++ Build Tools, Node.js 22.12 veya üzeri, PowerShell 7 ve Evergreen WebView2 kullanın. Bağımsız kurulum aracı Windows .NET Framework derleyicisini kullanır.

```powershell
npm ci --prefix apps/desktop
npm --prefix apps/desktop run check
cargo test --locked --workspace
npm --prefix apps/desktop run tauri -- build --target x86_64-pc-windows-msvc -- --locked
./scripts/build-setup.ps1
```

Çıktılar `target/x86_64-pc-windows-msvc/release` altına yazılır. Kontrollerin tamamı için [katkı kılavuzuna](CONTRIBUTING.md) bakın.

</details>

MultiHear, Microsoft’un sabitlenmiş yükleyicisi için dar kapsamlı GPLv3 7. madde izniyle **yalnız GNU GPLv3** kapsamında sunulur. Ticari dağıtım geçerli lisans koşullarıyla mümkündür. Kapsanan dağıtımlarda karşılık gelen kaynak sağlanmalıdır. [Lisans](LICENSE) · [Yükleyici izni](LICENSE-EXCEPTION.md) · [Üçüncü taraf bildirimleri](THIRD-PARTY-NOTICES.md) · [Güvenlik](SECURITY.md)

[Marka kılavuzu](brand/multihear-brand-guidelines.md)


Yayımlanmış v0.1.0 üretim güncelleme anahtarı beta.2 ile uyumludur. Yerel veya eski test derlemeniz güncellemeyi sunmazsa verileri korumak için MultiHear.Setup.exe ile bir defalık mevcut kurulum üzerine güncelleyin. Stable kanalı henüz yayımlanmadı.
