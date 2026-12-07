// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
using System.Collections.Generic;

namespace MultiHearSetup
{
    static class Text
    {
        static readonly Dictionary<string, string[]> Copy = new Dictionary<string, string[]> {
            { "title", new[] { "MultiHear Setup", "MultiHear Kurulumu" } },
            { "license", new[] { "License", "Lisans" } },
            { "licenseSummary", new[] { "MultiHear uses GNU GPL version 3 only with a limited WebView2 loader permission under section 7. Source and notices are available with the GitHub release.", "MultiHear, WebView2 yükleyicisi için sınırlı 7. madde izniyle yalnızca GNU GPL sürüm 3 koşullarında sunulur. Kaynak kodu ve bildirimler GitHub sürümüyle birlikte sağlanır." } },
            { "close", new[] { "Close setup", "Kurulumu kapat" } },
            { "language", new[] { "Switch language", "Dili değiştir" } },
            { "appearance", new[] { "Switch appearance", "Görünümü değiştir" } },
            { "welcome", new[] { "Welcome to MultiHear", "MultiHear’a hoş geldiniz" } },
            { "welcomeBody", new[] { "Play audio from your phone and PC through the same headphones.", "Telefon ve bilgisayar sesini aynı kulaklıktan dinleyin." } },
            { "continue", new[] { "Continue", "Devam et" } },
            { "location", new[] { "Installation location", "Kurulum konumu" } },
            { "locationBody", new[] { "Choose where MultiHear will be installed for your Windows account.", "MultiHear’ın Windows hesabınız için kurulacağı konumu seçin." } },
            { "browse", new[] { "Browse…", "Gözat…" } },
            { "shortcuts", new[] { "Add desktop and Start menu shortcuts", "Masaüstüne ve Başlat menüsüne kısayol ekle" } },
            { "startup", new[] { "Start MultiHear in the tray when I sign in", "Oturum açtığımda MultiHear’ı tepside başlat" } },
            { "back", new[] { "Back", "Geri" } },
            { "cancel", new[] { "Cancel", "İptal" } },
            { "install", new[] { "Install MultiHear", "MultiHear’ı kur" } },
            { "maintenance", new[] { "Manage MultiHear", "MultiHear’ı yönet" } },
            { "versions", new[] { "Installed {0}   ·   Setup {1}", "Yüklü sürüm {0}   ·   Kurulum {1}" } },
            { "update", new[] { "Update", "Güncelle" } },
            { "reinstall", new[] { "Reinstall", "Yeniden kur" } },
            { "repair", new[] { "Repair", "Onar" } },
            { "repairHelp", new[] { "Repair restores installation files and keeps your preferences.", "Onarım, tercihlerinizi koruyarak kurulum dosyalarını yeniler." } },
            { "newer", new[] { "A newer or unrecognized version is installed. Use its setup package to update or repair.", "Daha yeni veya tanınmayan bir sürüm yüklü. Güncelleme ya da onarım için o sürümün kurulumunu kullanın." } },
            { "uninstall", new[] { "Uninstall", "Kaldır" } },
            { "removeTitle", new[] { "Remove MultiHear", "MultiHear’ı kaldır" } },
            { "removeBody", new[] { "Both options stop the installed receiver and remove its files, shortcuts, and sign-in entry.", "Her iki seçenek de yüklü alıcıyı durdurur, dosyalarını, kısayollarını ve oturum açma kaydını kaldırır." } },
            { "standard", new[] { "Keep my settings", "Ayarlarımı koru" } },
            { "complete", new[] { "Remove app and data", "Uygulamayı ve verileri kaldır" } },
            { "removeData", new[] { "Remove saved MultiHear data", "Kaydedilen MultiHear verilerini sil" } },
            { "confirmClean", new[] { "Remove saved data?", "Kaydedilen veriler silinsin mi?" } },
            { "cleanBody", new[] { "Delete this Windows account’s MultiHear settings, trusted devices, diagnostics, WebView2 cache, and introduction history. A subsequent install starts fresh.", "Bu Windows hesabındaki MultiHear ayarları, güvenilen cihazlar, tanılama verileri, WebView2 önbelleği ve tanıtım geçmişi silinecek. Sonraki kurulum yeni bir kurulum olarak başlayacak." } },
            { "cleanShared", new[] { "Portable copies that use this Windows account’s default MultiHear profile share these settings. Their executable files stay in place.", "Bu Windows hesabının varsayılan MultiHear profilini kullanan taşınabilir kopyalar bu ayarları paylaşır. Uygulama dosyaları yerinde kalır." } },
            { "delete", new[] { "Delete saved data", "Kaydedilen verileri sil" } },
            { "preparing", new[] { "Preparing installation files…", "Kurulum dosyaları hazırlanıyor…" } },
            { "installing", new[] { "Installing MultiHear…", "MultiHear kuruluyor…" } },
            { "updating", new[] { "Updating MultiHear…", "MultiHear güncelleniyor…" } },
            { "repairing", new[] { "Restoring the installation…", "Kurulum dosyaları yenileniyor…" } },
            { "removing", new[] { "Removing MultiHear…", "MultiHear kaldırılıyor…" } },
            { "cleaning", new[] { "Removing saved MultiHear data…", "Kaydedilen MultiHear verileri siliniyor…" } },
            { "verifying", new[] { "Verifying the installed version…", "Yüklü sürüm doğrulanıyor…" } },
            { "setupRunning", new[] { "Setup is running. You can close this window when the operation finishes.", "Kurulum sürüyor. İşlem tamamlandığında bu pencereyi kapatabilirsiniz." } },
            { "ready", new[] { "MultiHear is ready", "MultiHear hazır" } },
            { "readyBody", new[] { "Open MultiHear to get started.", "Başlamak için MultiHear’ı açın." } },
            { "removed", new[] { "MultiHear was removed", "MultiHear kaldırıldı" } },
            { "preserved", new[] { "Your settings were kept for a future installation.", "Ayarlarınız sonraki kurulum için korundu." } },
            { "cleared", new[] { "Saved app data was removed from this Windows account.", "Kaydedilen uygulama verileri bu Windows hesabından silindi." } },
            { "launch", new[] { "Launch MultiHear", "MultiHear’ı aç" } },
            { "done", new[] { "Done", "Bitti" } },
            { "retry", new[] { "Return to Setup", "Kuruluma dön" } },
            { "error", new[] { "Setup could not finish", "Kurulum tamamlanamadı" } },
            { "errorBody", new[] { "Check the details or close any running MultiHear window and try again.", "Ayrıntıları inceleyin veya açık MultiHear pencerelerini kapatıp tekrar deneyin." } }
        };

        internal static string Get(string key, bool tr) { return Copy[key][tr ? 1 : 0]; }
    }
}
