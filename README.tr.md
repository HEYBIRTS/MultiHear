# MultiHear

**Birden çok cihaz. Tek kulaklık.**

[English](README.md) · [Lisans](LICENSE) · [Kurulum ve bakım](docs/installer.md) · [Sorun bildir](https://github.com/HEYBIRTS/MultiHear/issues/new/choose)

![Örnek Bluetooth kaynaklarıyla MultiHear genel görünümü](docs/media/overview.webp)

MultiHear, Bluetooth ile bağlı bir telefonun sesini Windows ses çıkışına yönlendirir. Telefon ve bilgisayar sesini aynı kulaklık veya hoparlörden dinleyebilirsiniz.

## Kullanım

1. Telefonu Windows Bluetooth ayarlarından eşleştirin.
2. MultiHear’da cihazın yanındaki **Bağlan** düğmesini seçin.
3. Telefonda medya oynatın. Gerekirse ses çıkışı olarak bilgisayarı seçin.
4. Otomatik bağlantı için **Cihaz tercihleri** altında önce **Bu cihaza güven**, ardından **Otomatik bağlan** seçeneğini açın.

**Bağlı** durumu, Windows’un ses bağlantısını açtığını bildirir. Medyanın gerçekten oynatıldığını dinleyerek doğrulayabilirsiniz.

Bluetooth kaynak listesi Windows’taki eşleştirmeleri izler. Windows’tan kaldırılan telefon MultiHear listesinden de çıkar ve o telefona ait güven ile otomatik bağlantı tercihleri silinir. Eşleştirmesi devam eden bir telefonun ses arabirimi geçici olarak kullanılamıyorsa güven tercihi korunur.

**Ses** ve **Ayarlar** sayfalarında etkin Windows varsayılan çıkışını görebilir, bir ses çıkışını ve isteğe bağlı bir yedek aygıtı kaydedebilirsiniz. **Windows varsayılanını izle** seçeneği geçerli Windows çıkışını kullanır. Bir aygıt yeniden kullanılabilir olduğunda uygulama onu Windows kimliğinden tanır ve yeniden önerir. Ses çıkışını değiştirmek için **Windows Ses ayarlarını aç** düğmesini kullanın ve aygıtı Windows’ta seçin. Bu değişiklik Windows varsayılanını etkiler. Arka plandaki alıcı da Windows ses yönlendirmesini kullanır.

Telefon görüşmeleri ve bilgisayar mikrofonunu telefona aktarma bu sürümde kullanılamaz. Arama sonrasında telefon medyası duyulmazsa telefonda önce kendi hoparlörünü, ardından bilgisayarı seçin. [Windows ses incelemesi](docs/windows-audio.md)

**Simge durumuna küçült** pencereyi görev çubuğundan erişilebilir tutar. **Kapat** seçeneği alıcıyı sistem tepsisinde çalışır durumda bırakır. Varsayılan olarak pencere ve WebView2 kapatılır. Pencereyi gizleyip kaldığınız yerden açmak için **Pencereyi tepside hazır tut** seçeneğini etkinleştirin. **Windows oturum açılışında başlat** ve **Sistem tepsisinde başlat** birlikte etkinse MultiHear, WebView2’yi yüklemeden çalışır. Tepsideki **MultiHear’dan çık** komutu bağlantıları sonlandırır ve uygulamayı kapatır. Oturum açılışı tercihi korunur.

İlk etkileşimli açılışta sekiz sayfalık tanıtım gösterilir. Tanıtım ilerlemeyi kaydeder ve Ayarlar veya Hakkında bölümünden yeniden açılabilir. **Hakkında** bölümünde yüklü sürüm, sürüm kanalı, güncelleme durumu ve bildirimler yer alır. MultiHear, GitHub’daki kararlı ve beta kanallarında imzalı güncellemeleri sabitlenmiş doğrulama anahtarıyla denetler. Bluetooth sesi kullanılırken yüklemeyi erteler. [Güncelleme ve yayın yönergeleri](docs/updates.tr.md) · [Değişiklik günlüğü](CHANGELOG.md)

## Derleme ve tanılama

Etkileşimli kurulum, onarım veya kaldırma için **MultiHear Setup.exe** dosyasını kullanın. Standart kaldırma kişisel ayarları korur. Tam kaldırma, uygulama profilini silmeden önce onay ister. NSIS paketi sessiz kurulum için kullanılabilir. [Windows kurulum ve bakım kılavuzu](docs/installer.md)

Windows x64, Microsoft C++ derleme araçları, Windows SDK, Evergreen WebView2, Rust ve Node.js gerekir. Ayrıntılı komutlar için [İngilizce kılavuza](README.md) bakın.

```powershell
cargo run --locked -p multihear-cli -- probe
cargo run --locked -p multihear-cli -- outputs
cargo run --locked -p multihear-cli -- telephony-probe
cargo run --locked -p multihear-cli -- agent-status
Set-Location apps/desktop
npm ci
npm run tauri build -- --target x86_64-pc-windows-msvc -- --locked
```

Ayarlar `%LOCALAPPDATA%\MultiHear` altında saklanır. **Tanılamayı dışa aktar**, cihaz ve çıkış adlarıyla Bluetooth kimlikleri çıkarılmış bir yerel rapor oluşturur. Ses kaydı oluşturulmaz.

Windows 11 x64 derleme 26300.9974 üzerinde Intel Wireless Bluetooth ve Realtek ses çıkışıyla telefon ve bilgisayar sesinin birlikte çaldığı doğrulandı. Ayrı bir dinleme denemesinde iki eşleşmiş telefonun sesi aynı bilgisayar çıkışında birlikte duyuldu. Windows 10 2004 ve sonrası ile Windows 11 x64 hedeflenir. Diğer Windows sürümleri ve ses donanımları ayrıca doğrulanmalıdır. Telefon görüşmeleri, bilgisayar mikrofonunu telefona aktarma ve kaynak başına bağımsız ses yönlendirme desteklenen özellikler arasında değildir. [QA raporu](QA_REPORT.md)

Masaüstü penceresi Microsoft Edge WebView2 Evergreen Runtime gerektirir. Çalışma zamanı yüklü değilse NSIS yükleyicisi Microsoft’un kurulum programını indirir. Bu adım internet bağlantısı gerektirir.

## İndirme ve lisans

Windows x64 sürümü, kurulum dosyalarıyla birlikte eşleşen kaynak kodu, üçüncü taraf bildirimlerini ve SHA-256 değerlerini sunacak. **MultiHear Setup.exe** etkileşimli kurulum, **MultiHear Portable.exe** taşınabilir kullanım, **MultiHear_0.1.0_x64-setup.exe** ise geleneksel veya sessiz kurulum içindir. Önizleme paketlerinde Windows Authenticode imzası bulunmaz. [GitHub sürümleri](https://github.com/HEYBIRTS/MultiHear/releases)

Yeni v0.1.0 kurulumları Beta kanalını kullanır ve daha yeni imzalı beta sürümlerini otomatik denetler. Otomatik indirme ve kurulum isteğe bağlıdır. Mevcut kanal tercihi korunur. Kararlı kanalın akışı yayımlanmaz. [İmzalı beta akışı](https://github.com/HEYBIRTS/MultiHear/releases/tag/multihear-beta)

MultiHear katkıda bulunanları projeyi garanti vermeden [yalnızca GNU GPL sürüm 3](LICENSE) kapsamında sunar. Ticari kullanım ve dağıtım GPLv3 koşullarıyla mümkündür. Dağıtılan türev çalışmalar için geçerli kaynak kodu ve lisans yükümlülükleri korunur. Üçüncü taraf bileşenleri kendi lisanslarını korur. [Üçüncü taraf bildirimleri](THIRD-PARTY-NOTICES.md)

[GPLv3 7. madde ek izni](LICENSE-EXCEPTION.md) yalnızca belirtilen Microsoft x64 statik yükleyicisini kapsar. MultiHear kaynak kodu ve GPL kapsamındaki değişiklikler için GPLv3 koşulları ve karşılık gelen kaynak yükümlülükleri geçerlidir.
