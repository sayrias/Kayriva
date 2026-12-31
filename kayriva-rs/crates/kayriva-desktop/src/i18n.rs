//! Lightweight runtime English/Turkish localization table for `kayriva-desktop`.
//! Default language is English (`en`); passing `"tr"` returns the original Turkish text.

#[inline]
pub fn is_en(lang: &str) -> bool {
    !lang.eq_ignore_ascii_case("tr")
}

pub fn t(lang: &str, tr: &'static str) -> &'static str {
    if !is_en(lang) {
        return tr;
    }
    match tr {
        // Sidebar & titlebar
        "Yeni sohbet" => "New chat",
        "Sohbetlerde ara…" => "Search chats…",
        "Not defterleri" => "Notebooks",
        "Yeni not defteri" => "New notebook",
        "Projeler" => "Projects",
        "Proje yok" => "No projects",
        "Sohbetler" => "Chats",
        "Henüz sohbet yok" => "No chats yet",
        "Sonuç bulunamadı" => "No results found",
        "Ayarlar" => "Settings",
        "Klasör yolu…" => "Folder path…",
        "Ekle" => "Add",
        "Çık" => "Exit",

        // Welcome & Starter Cards
        "Merhaba,\nsana nasıl yardımcı olabilirim?" => "Hello,\nhow can I help you?",
        "Bir fikir geliştir, koduna odaklan veya merak ettiğin bir konuyu araştır." => {
            "Develop an idea, focus on your code, or research any topic."
        }
        "Birlikte kodlayalım" => "Let's code together",
        "Bir proje fikrim var. Önce gereksinimleri birlikte netleştirelim." => {
            "I have a project idea. Let's clarify the requirements first."
        }
        "Bir konuyu araştır" => "Research a topic",
        "Yerel yapay zekâ modellerinde bellek kullanımını araştır." => {
            "Research memory usage in local AI models."
        }
        "Modelini seçerek başla" => "Start by choosing a model",
        "İstemler" => "Prompts",

        // Notebook Home & Modal
        "Not defteri adı…" => "Notebook title…",
        "Şablon türü" => "Template type",
        "Ders & Sınav" => "Study & Exam",
        "Araştırma" => "Research",
        "Proje Dokümantasyonu" => "Project Docs",
        "Kitap Özeti" => "Book Summary",
        "İsteğe bağlı ilk kaynak / özet notu…" => "Optional starter source or note…",
        "Konu başlığını gir, bir tür seç ve istersen başlangıç notunu ekle." => {
            "Enter a title, pick a template type, and optionally add a starter note."
        }
        "Adı değiştir" => "Rename",
        "Yeni ad…" => "New name…",
        "Kaynak ekle" => "Add source",
        "Kaynak" => "Source",
        "Not defterine kaynak veya not ekle" => "Add a source or note to this notebook",
        "PDF / Markdown / metin dosya yolu…" => "PDF / Markdown / text file path…",
        "Dosyayı ekle" => "Import file",
        "Bölüm başlığı…" => "Section title…",
        "Kaynak veya çalışma notu metnini yapıştır (#etiket ekleyebilirsin)…" => {
            "Paste source or study note text (supports #tags)…"
        }
        "Bölüm olarak ekle" => "Add as section",
        "Bölümlerden test" => "Quiz from sections",
        "Bilgi kartları" => "Flashcards",
        "Kavram haritası" => "Mind map",
        "Önceki sohbetler" => "Previous chats",
        "Bu not defterindeki sohbetler burada gösterilir." => {
            "Chats in this notebook appear here."
        }

        // Composer & + menu
        "Projesiz sohbet" => "No project",
        "·  Bu bilgisayar" => "·  This computer",
        "Not defteri" => "Notebook",
        "Proje dosyaları" => "Project files",
        "Bir şey sor..." => "Ask anything...",
        "Model seç" => "Select model",
        "Yüklü model yok." => "No installed models.",
        "Modlar" => "Modes",
        "Plan modu" => "Plan mode",
        "Derin düşünme" => "Deep thinking",
        "Araçlar" => "Tools",
        "Öğrenme" => "Learning",
        "Rehberli öğrenme" => "Guided learning",
        "Çalışma araçları" => "Study tools",
        "Test" => "Quiz",
        "Liste" => "Checklist",
        "Harita" => "Mind map",
        "Dosyalar" => "Files",
        "Şablon kaydet" => "Save template",
        "Araç onayı bekleniyor" => "Tool approval required",
        "Onayla" => "Approve",
        "Reddet" => "Reject",

        // Common buttons
        "Oluştur" => "Create",
        "Kaydet" => "Save",
        "Kaydet *" => "Save *",
        "İptal" => "Cancel",
        "Sil" => "Delete",
        "Temizle" => "Clear",
        "Yenile" => "Refresh",
        "Düzenle" => "Edit",
        "Önizle" => "Preview",
        "Aç" => "Expand",
        "Daralt" => "Collapse",
        "Kapat" => "Close",
        "Seç" => "Select",
        "İndir" => "Download",
        "Sıfırla" => "Reset",
        "Kullan" => "Use",
        "Geri al" => "Restore",
        "Açık" => "On",
        "Kapalı" => "Off",
        "Gönder" => "Submit",
        "Geç" => "Skip",
        "Bitir" => "Finish",
        "İpucu" => "Hint",
        "Süre" => "Timer",
        "Karıştır" => "Shuffle",
        "Biliyorum" => "Know it",
        "Tekrar et" => "Review again",
        "Baştan çöz" => "Restart",
        "Yanlışları tekrar çöz" => "Retry missed",
        "Yanlışları notlara kaydet" => "Save missed to notes",
        "Bu dalı açıkla" => "Explain this branch",
        "Kalanları açıkla" => "Explain remaining",

        // Message actions & Overview & Palette
        "Kopyala" => "Copy",
        "Dallan" => "Fork",
        "Yeniden" => "Retry",
        "Bölüm kaydet" => "Save section",
        "Sabitle" => "Pin",
        "Sabitli" => "Pinned",
        "İncele" => "Review",
        "Genel bakış" => "Overview",
        "İnceleme" => "Review",
        "Terminal" => "Terminal",
        "Bağlantılar / MCP" => "Connections / MCP",
        "Arka plan görevleri" => "Background tasks",
        "Sohbeti dışa aktar (.md)" => "Export chat (.md)",
        "Sohbeti dışa aktar (.html)" => "Export chat (.html)",
        "Komut, /mod, şablon veya dosya ara… (Esc)" => {
            "Search commands, /modes, templates, or files… (Esc)"
        }
        "Eşleşen komut bulunamadı" => "No matching command",
        "Eşleşen dosya veya @not bulunamadı" => "No matching file or @not",
        "Çalışma notlarını bağlama ekle" => "Attach notebook notes to context",

        // Side pane
        "Ana ekran" => "Home",
        "Dosya aç" => "Open file",
        "Tümünü gör" => "View all",
        "Proje seçilmedi" => "No project selected",
        "İzole çalışma dalı" => "Isolated worktree branch",
        "İzole dal aç" => "Create worktree",
        "Dalı temizle" => "Clean up",
        "Yama (.patch)" => "Patch (.patch)",
        "Değişiklik yok." => "No changes.",
        "Bölümler ve Kaynaklar" => "Sections & Sources",
        "Bölümlerde veya #etiket ara…" => "Search sections or #tag…",
        "Henüz bölüm yok" => "No sections yet",
        "Eşleşen bölüm bulunamadı" => "No matching sections",
        "Orta ekranda sohbet ettikçe model yanıtları otomatik olarak bölümlere ayrılıp buraya eklenir; istersen '+ Kaynak' ile dosya/PDF veya not ekleyebilirsin." => {
            "As you chat inside this notebook, replies are automatically organized into sections here. Use '+ Source' to import files, PDFs, or notes."
        }
        "Kartlar" => "Cards",
        "Föy" => "Sheet",
        "Föy (.md)" => "Sheet (.md)",
        "Anki al" => "Import Anki",
        "Bağlama ekle" => "Use as context",
        "Notlardan test" => "Quiz from notes",
        "Çalışma not defteri boş" => "Notebook is empty",
        "Notlarda veya #etiket ara…" => "Search notes or #tag…",

        // Settings Navigation & Tabs
        "Genel" => "General",
        "Modeller" => "Models",
        "Bağlantılar" => "Connections",
        "İş bölümü" => "Teamwork",
        "Kullanım" => "Usage",
        "Hakkında" => "About",
        "Nasıl kullanılır" => "Guide",
        "Temel" => "Basic",
        "Bellek ve Hız" => "Memory & Speed",
        "Uzak GPU" => "Remote GPU",
        "Gizlilik ve İstem" => "Privacy & Prompt",
        "Dil ve motor" => "Language & runtime",
        "Dil" => "Language",
        "Çalışma motoru" => "Inference engine",
        "Davranış" => "Behavior",
        "Model hazırlığı" => "Model warmup",
        "İşlem onayı" => "Tool approval",
        "Yanıt görünümü" => "Reply display",
        "Çalışma turu sınırı" => "Max tool rounds",
        "Çalışma süresi" => "Run timeout",
        "Masaüstü bildirimleri" => "Desktop notifications",
        "Donanım ve bellek yerleşimi" => "Hardware & memory placement",
        "Bellek yaklaşımı" => "Memory profile",
        "Bellek kullanımı" => "Acceleration",
        "GPU katmanı" => "GPU layers",
        "RAM sınırı" => "RAM limit",
        "VRAM sınırı" => "VRAM limit",
        "Bağlam (token)" => "Context (tokens)",
        "Yanıt sınırı (token)" => "Max reply (tokens)",
        "KV önbellek (GGUF)" => "KV cache (GGUF)",
        "CPU iş parçacığı" => "CPU threads",
        "Sıcaklık" => "Temperature",
        "Görsel projektörü (mmproj)" => "Vision projector (mmproj)",
        "Eşleşen mmproj dosya yolu..." => "Matching mmproj file path...",
        "Otomatik" => "Auto",
        "Uzak GPU Sunucuları" => "Remote GPU Servers",
        "Sunucu ekle" => "Add server",
        "Colab defterini aç" => "Open Colab notebook",
        "Yolu kopyala" => "Copy path",
        "Modelleri Tara" => "Scan models",
        "Bağlantıyı test et" => "Test connection",
        "Modeli Yükle" => "Load model",
        "Belleği Boşalt" => "Unload",
        "Doldur" => "Fill",
        "Colab JSON kartı" => "Colab JSON card",
        "Bağlantı etiketi" => "Connection label",
        "Uzak API adresi" => "Remote API URL",
        "Uzak model kimliği" => "Remote model ID",
        "Ortam değişkeni" => "Env variable",
        "Oturum anahtarı (RAM)" => "Session key (RAM)",
        "Sistem istemi" => "System prompt",

        // Models Page
        "Model, marka veya kuant ara…" => "Search model, brand, or quant…",
        "Tümü" => "All",
        "Yüklü" => "Installed",
        "Sansürsüz" => "Uncensored",
        "Kodlama" => "Coding",
        "Düşünme" => "Thinking",
        "Aileler" => "Families",
        "Varyantlar" => "Variants",
        "Önerilen" => "Recommended",
        "En güçlü" => "Most capable",
        "En küçük boyut" => "Smallest",
        "Gelişmiş" => "Advanced",
        "Yerel model ekle" => "Add local model",

        // Usage Page
        "Anlık" => "Live",
        "Bugün" => "Today",
        "7 gün" => "7 days",
        "30 gün" => "30 days",
        "Toplam token" => "Total tokens",
        "Girdi" => "Input",
        "Çıktı" => "Output",
        "İstek" => "Requests",
        "Modellere göre" => "By model",
        "Çalışma alanı özeti" => "Workspace summary",
        "Uzak sunucular" => "Remote servers",
        "Katalog" => "Catalog",

        // Wave 56 — Web search, local engine & memory controls
        "Web araması" => "Web search",
        "Yerel motor" => "Local engine",
        "Çalışma motoru kurulumu" => "Runtime installation",
        "Kontrol et" => "Check",
        "Yükle" => "Load",
        "Boşalt" => "Unload",

        // Wave 57 — Updater, attachments & image viewer
        "Ek dosya / Görsel" => "Attach file / Image",
        "Ek dosya" => "Attach",
        "Şablon" => "Template",
        "Web arama motoru" => "Web search engine",
        "Brave API env değişkeni" => "Brave API env var",
        "Tavily API env değişkeni" => "Tavily API env var",
        "Devam et" => "Continue",
        "Sınırsız" => "Unlimited",
        "Kur ve yeniden başlat" => "Install & restart",
        "Uzakta indir" => "Remote download",
        "İndir ve doğrula" => "Download & verify",
        "Klasörü aç" => "Open folder",
        "Görsel görüntüleyici" => "Image viewer",

        _ => tr,
    }
}
