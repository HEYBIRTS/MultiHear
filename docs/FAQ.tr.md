# Sık sorulan sorular

[English](FAQ.md) · [İndirmeler](https://github.com/HEYBIRTS/MultiHear/releases/tag/v0.1.0)

## Uyumluluk

| Yapılandırma | v0.1.0 durumu |
| --- | --- |
| Windows 11 x64, derleme 26300.9974 | Intel Wireless Bluetooth ve Realtek kablolu çıkışla fiziksel olarak test edildi |
| Tek çıkışta telefon ve bilgisayar sesi | Kontrollü dinleme denemesinde birlikte duyuldu |
| Eşleştirilmiş iki Bluetooth kaynağı | İki telefon aynı Realtek çıkışında eşzamanlı duyuldu |
| Windows 10 2004 ve üzeri ile diğer Windows 11 derlemeleri | Windows API desteği hedeflenir. Windows 10 ve diğer Windows 11 derlemeleri fiziksel olarak doğrulanmadı |
| Diğer USB veya Bluetooth çıkışlar ve Bluetooth adaptörleri | Donanıma bağlıdır. Genel uyumluluk doğrulanmadı |
| WebView2 Evergreen | Masaüstü penceresi için gerekir. Çalışma zamanının bulunmadığı temiz Windows ortamında ilk kurulum doğrulanmadı |
| ARM64 paketleri, eller serbest arama, mikrofon aktarımı, kaynak başına yönlendirme | Bu sürümde kullanılamaz |

Cihazın uyumlu Klasik Bluetooth A2DP kaynak desteği olmalıdır. Alım ve çalma yolunu Windows yönetir. [Fiziksel test ayrıntıları](../QA_REPORT.md)

## Windows SmartScreen ve sağlama toplamları

EXE dosyalarında Authenticode yayımcı imzası yoktur. SmartScreen, dosya özeti ve yayımcı sertifikası gibi itibar sinyallerini değerlendirir. Bilinmeyen itibar uyarı oluşturabilir. Windows veya kuruluş ilkesi çalıştırmayı engelleyebilir. Windows korumasını açık tutun. [Microsoft SmartScreen kılavuzu](https://learn.microsoft.com/tr-tr/windows/apps/package-and-deploy/smartscreen-reputation)

Dosyayı [resmî sürümden](https://github.com/HEYBIRTS/MultiHear/releases/tag/v0.1.0) indirin. SHA-256 değerini [SHA256SUMS.txt](https://github.com/HEYBIRTS/MultiHear/releases/download/v0.1.0/SHA256SUMS.txt) içindeki ilgili satırla karşılaştırın. GitHub, Portable ve Setup dosya adlarında nokta kullanır. Sağlama listesinde boşluk içeren özgün dosya adları yer alır.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\MultiHear.Setup.exe
```

Eşleşen özet, dosya içeriğinin sürüm listesiyle aynı olduğunu gösterir. Tauri imzası, imzalı güncelleme bildirimini ve sürüme bağlı NSIS dosyasını ayrıca doğrular. Bu işlem Windows yayımcı kimliğini doğrulamaz.

## Telefonum neden görünmüyor?

Windows’ta eşleştirin, Klasik Bluetooth ses desteğini kontrol edin ve MultiHear listesini yenileyin. Eşleştirmesi kaldırılan kaynak, uygulama listesinden de çıkar. Gerekirse telefonun ses çıkışı olarak bilgisayarı seçin.

## Pencereyi kapatmak sesi durdurur mu?

Ana pencere kapandığında tepsi alıcısı çalışmaya devam eder. Sesi durdurmak ve tamamen çıkmak için tepsi menüsünden **MultiHear’dan çık** seçeneğini kullanın.

## Beta otomatik güncellenir mi?

Yeni kurulumlar imzalı Beta akışını otomatik denetler. Otomatik indirme ve kurulum için ayrı onay gerekir. Kararlı akış yayımlanmadı. GitHub üzerinden gerçek bir yükseltme daha yeni imzalı bir betayı bekliyor. [İmzalı güncellemeler](updates.tr.md)
