# Yazılım güncellemeleri

[English](updates.md)

İlk herkese açık v0.1.0 sürümü betadır. Yeni kurulumlarda veya kayıtlı bir kanal tercihi bulunmadığında Beta kullanılır. İmzalı güncellemeler otomatik denetlenir. Otomatik indirme ve kurulum isteğe bağlıdır. Kayıtlı kanal tercihi korunur. İlk onaylı kararlı sürüme kadar kararlı akış yayımlanmaz.

| Kanal | İmzalı bildirim | Ayrık imza |
| --- | --- | --- |
| Beta | [latest.json](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-beta/latest.json) | [latest.json.sig](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-beta/latest.json.sig) |
| Kararlı | [latest.json](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-stable/latest.json) | [latest.json.sig](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-stable/latest.json.sig) |

Uygulama bildirim dosyasının ayrık imzasını ve NSIS yükleyicisinin sürüme bağlı Tauri imzasını sabitlenmiş açık anahtarla doğrular. Yalnızca daha yeni sürümler sunulur. Kararlı kanal SemVer ön sürümlerini reddeder. GitHub'daki beta etiketi kararlı kanalı değiştirmez. Bağlı ses varken yükleme ertelenir. Tauri güncelleme imzası Windows Authenticode yayımcı imzasından ayrıdır.

Yetkili bakımcılar korumalı `release-signing` ortamında üretim anahtarını ve şifresini kullanır. Özel anahtar kaynak veya sürüm eklerine konmaz. İmzalı EXE ile eşleşen kaynak ve bildirimler sürüm etiketi altında yayımlanır. Kanal etiketine yalnızca aynı derlemeden gelen `latest.json` ve `latest.json.sig` çifti yüklenir. [İngilizce teknik ayrıntılar](updates.md) · [GitHub sürümleri](https://github.com/HEYBIRTS/MultiHear/releases)

Gerçek GitHub yükseltmesi ancak daha yeni bir imzalı sürüm uygulama tarafından indirilip kurulduktan sonra doğrulanmış sayılır.
