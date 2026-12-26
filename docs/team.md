# Başka bir asistanla iş bölümü

Başka bir asistan Kayriva’ya araştırma veya analiz işi bırakabilir. Yerel model bu işi yürütüp sonucu geri verir. Bağlantı, kullandığın asistanın MCP ayarlarına eklenir.

1. Uygulamayı aç, model ve motor kurulumunu tamamla.
2. Ayarlar → İş bölümü içinde **Yeni profil** ile profil ekle; mevcut profil için **Profili düzenle** bölümünü aç. **Asistan adı**, **Rol**, **Yerel model**, **Bağlantı biçimi** ve **Talimatlar** alanlarını doldurup **Profili kaydet** düğmesine bas. Araştırmacı, editör, danışman gibi istediğin rolü kullanabilirsin.
3. **MCP ile görev kabul et** seçeneğini aç.
4. **Bağlantıyı kopyala** düğmesine bas; istemcinin desteklediği TOML veya `mcpServers` JSON yapılandırmasını diğer asistanın stdio MCP yapılandırmasına ekle ve o istemcinin yöntemine göre etkinleştir.
5. Asistana devredilecek görevi belirt. Örneğin araştırmayı yerel asistana bırakıp yazma/düzenleme görevini diğer asistanda tutabilirsin.

Uygulama seçimi bağlantıyı otomatik kurmaz ve dış asistanın kimliğini doğrulamaz. **i** düğmesi kurulum adımlarını açıklar. Her bağlantı `--profile` kimliği taşır; gelen işler bu profilin rolü, talimatları ve model seçimiyle kuyruklanır. Başka profilin işleri listelenemez, okunamaz veya iptal edilemez. Yerel SQLite’a erişebilen süreçler için bu bir güvenlik sınırı değildir.

Bu profil yalnızca devredilen görevlerde uygulanır. Normal sohbetin genel sistem talimatını değiştirmez. Kuyruğa alınan görev profilin o andaki kopyasını kullanır; profil değişikliği sonraki görevlerde geçerlidir.

Aynı sayfadan **Asistan yanıtı** veya **Web araştırması** seçerek görev oluşturabilirsin. Araştırmada Hızlı, Detaylı ve Uzun seçenekleri vardır. Listeden görev seçildiğinde sonucu görünür; durdurma ikonu seçili görevi iptal eder.

Kopyalanan yapılandırma gerçek Python yolu, proje kökü ve `PYTHONPATH` içerir; elle yol değiştirmene gerek yok. Köprü bulut sunucusu açmaz.

Araçlar:

| Araç | İş |
| --- | --- |
| `delegate_research` | Hızlı, detaylı veya uzun araştırma işini kuyruğa koyar |
| `ask_local_model` | Web araması olmadan yerel analiz işi bırakır |
| `get_task_result` | Kimliğiyle iş durumu ve sonucunu döndürür |
| `list_tasks` | Bu profile ait yakın işleri listeler |
| `cancel_task` | İşi durdurur |

İş oluşturma hemen kimlik döndürür. İstemci sonuç için en az beş saniye arayla kontrol edebilir; ana asistan bu sırada bağımsız iş yapabilir. Kayriva kapalı veya dış görev kabulü kapalıysa dışarıdan yeni işler reddedilir. Uygulama kapanınca heartbeat kapanır; profile ait kabul tercihi saklanır ve bir sonraki açılışta yeniden etkin olur. Çevrimdışı mod bütün dış görev kabulünü kapatır. Köprü ile oluşturulan işler MCP araç çağrısı yapmaz; analiz/arama ve model üretimi yapar.

İş bölümü iki asistanın otomatik olarak aynı sohbeti paylaştığı anlamına gelmez. Dış asistan yalnızca görev metnini gönderir ve sonucu alır. Bütün sohbet geçmişinin paylaşılması gerekmez.

Devredilen Web araştırması görevleri, görev türü ve MCP görev kabulüyle yetkilendirilen aramayı yürütür; ayrıca sohbet onay penceresinde beklemez. Bu görevler harici MCP araçlarını çalıştırmaz. Normal sohbetin web ve MCP işlemleri İşlem onayı menüsüne göre onay ister; proje okumaları Okumaları onayla modunda otomatik yapılabilir.

TOML çıktısı `mcp_servers`, JSON çıktısı `mcpServers` alanını kullanır. Kullandığın istemcinin MCP belgelerinden beklenen biçimi kontrol et; gerekirse yapılandırmayı onun ayar şemasına uyarla.

## Kayriva içinde birden fazla modelle çalışma

İş bölümü profilleri artık yerel modelleri ve açıkça yapılandırılan API modellerini birlikte çalıştırabilir. Profilin sağlayıcısını, modelini, rolünü ve talimatlarını kaydet; ekip alanında katılacak profilleri seç. Arayüzden birlikte çalışma için 2–6 profil seçilir; programlama API’si en fazla 12 profili destekler. Tek profil için normal Gönder düğmesi kullanılır. Eşzamanlılık 1–3 arasında seçilir; aynı proje kökünü kullanan koordinatörler toplamda en fazla üç model çalıştırır.

Üç çalışma biçimi vardır:

| Biçim | Gerçekte yapılan işlem |
| --- | --- |
| Paralel yanıtlar | Katılımcılar aynı asıl isteğe bağımsız yanıt verir; yanıtlar profil adlarıyla birlikte döner. |
| Karşılaştır ve birleştir | Katılımcılar önce taslak üretir. Seçilen değerlendirici, bunların gerçek metinlerini ayrı mesajlarla alıp son yanıtı oluşturur. Değerlendirici seçilmemişse listedeki son profil kullanılır. |
| Sıralı devir | Profiller listedeki sırayla çalışır. Her sonraki profil önceki sonuçları ve asıl görevi alır. |

Tek profil seçildiğinde ek değerlendirme isteği yapılmaz. Bir profil başarısız olursa diğer başarılı sonuçlar korunur; başarısız/yarım çıktılar tamamlanmış gibi gösterilmez. Değerlendirme sonucunun kaynak doğrulaması veya mutlak doğruluk garantisi yoktur. Diğer modellerin çıktıları güvenilmeyen taslak olarak etiketlenir; bütün normal sohbet geçmişi paylaşılmaz.

Yerel katılımcıların her biri ayrı ayar kopyası, çalışma klasörü ve motor örneği kullanır. GGUF motorları ayrı localhost portlarında çalışır. Normal sohbetin model seçimi değiştirilmez. İş bitiminde bu görev için açılan motor kapatılır; ana sohbetin kalıcı model tercihi bundan bağımsızdır.

### API profilleri

| Sağlayıcı | Bağlantı | Anahtar alanı |
| --- | --- | --- |
| OpenAI API | Resmî `/v1/responses`; SSE metin akışı | `OPENAI_API_KEY` gibi ortam değişkeninin **adı** |
| Gemini API | Resmî `v1beta/models/{model}:streamGenerateContent?alt=sse` | `GEMINI_API_KEY` gibi ortam değişkeninin **adı** |
| OpenAI uyumlu API | Açıkça yazdığın API köküne `/chat/completions` isteği | Sunucu gerektiriyorsa ortam değişkeni adı |

Model kimliği sağlayıcının hesabında kullanılabilir olmalıdır. Kayriva kendiliğinden daha yeni veya farklı bir modele geçmez. Resmî sağlayıcılar resmî sunucularına bağlanır; farklı sunucu için Uyumlu sağlayıcı seçilir. HTTPS gerekir; yalnızca loopback (`127.0.0.1`, `::1`, `localhost`) için HTTP kullanılabilir. URL içinde parola, anahtar, sorgu parametresi veya yönlendirme kabul edilmez. Ortam proxy ayarları ve otomatik yeniden denemeler kapalıdır.

Anahtarın kendisini profil alanına veya talimatlara yapıştırma. İşletim sistemi ortamında tanımla ve Kayriva’yı o ortamdan başlat. Kayriva ayarlara yalnız değişkenin adını kaydeder; anahtarı yalnız istek sırasında başlığa koyar. Sağlayıcı hata gövdesi günlüğe veya ekrana aktarılmaz. API isteği, görev metnini ve seçilen diğer katılımcıların çıktılarını sağlayıcıya gönderir; kişisel verileri buna göre değerlendir.

**ChatGPT/Gemini tüketici uygulamasındaki oturum veya abonelik API anahtarı ve API kullanım bakiyesi değildir.** API hesabı, model erişimi ve ücretlendirme sağlayıcının kendi koşullarına bağlıdır. Kayriva tüketici uygulamasının özel eklentilerini veya oturumunu taşımaz, web arayüzünü otomatik kullanmaz. Çevrimdışı mod API profillerini devre dışı bırakır.

Bu ekip akışı metin üretir. API profilleri yerel dosya/terminal/MCP araçlarını otomatik çalıştırmaz; araç şeması gönderilmeye çalışılırsa açık hata verir. Web araştırması işi Kayriva tarafından kaynaklar toplandıktan sonra hazırlanmış metni seçilen API modeline verebilir. Görüntü veya belge ekleri bu API adaptörlerinden örtük olarak gönderilmez.

### Süre, çıktı ve bellek bütçeleri

Her geçiş için 1–65.536 çıktı tokeni ve her görev için 1–3.600 saniye sınırı vardır; profil daha düşük bir sınır seçebilir. Profilde 0, görev varsayılanını kullanır. Değerlendirme ek bir üretim geçişidir: toplam çıktı üst sınırı, seçili taslak geçişleri ve değerlendirme geçişinin sınırlarının toplamına kadar çıkabilir. Bunlar ücret bütçesi değildir; girdi tokenleri ve sağlayıcı düşünme tokenleri de ücretli olabilir. OpenAI çıktı sınırı düşünme tokenlerini de kapsar. Gemini kullanım kaydında görünen çıktı ile düşünme tokenleri birlikte sayılır. Gerçek token bilgisi gelmezse tahmin kesin kullanım olarak sunulmaz.

Asıl istek, talimatlar ve önceki taslaklar toplamı 512 KiB UTF-8 metin sınırını aşarsa görev açık hata verir; taslaklar veya eski mesajlar sessizce kesilmez. Modelin kendi bağlam sınırı ayrıca geçerlidir. Çok uzun ekip görevlerinde katılımcı sayısını/çıktı sınırını azalt veya daha geniş bağlamı olan bir model seç.

Yerel yüklemeden önce RAM/VRAM hesaplanır ve bu projede eşzamanlı açılacak motorlar için atomik rezervasyon tutulur. İşletim sisteminin gösterdiği boş bellek ana sohbetin ve diğer uygulamaların kullanımını zaten düşer. Ekip rezervasyonları yüklenen model için tekrar tekrar düşülmez. Modeller tek tek sığıp beraber sığmıyorsa çalışma sıraya alınır ve bu durum açıklanır; bir model tek başına da sığmıyorsa yüklenmez. GPU boş alanı ölçülemiyorsa tahmin daha koruyucudur ve CPU planlaması yapılabilir. Bu hesap bir işletim sistemi kotası değildir; diğer uygulamaların eşzamanlı bellek değişimini veya donanım hatasını engelleyemez. Disk/swap fiziksel RAM veya GPU hızı oluşturmaz.

Durdur veya süre aşımı ağ akışını kapatır ve sahip olunan motoru durdurmaya çalışır. Donanım/sağlayıcı hemen durmazsa arayüz yine süre sınırında döner; kaynak rezervasyonu motor gerçekten kapanana kadar tutulur. Sağlayıcı isteği kabul etmişse bağlantının kapanması ücretli üretimin sunucuda kesin durduğu anlamına gelmez. Belirsiz bir hata kendiliğinden yeniden denenmez.

### Uygulama API’si ve doğrulama

`validate_profile(profile)` kayıt öncesi yerel doğrulama yapar. `make_profile_config` ayarları kullanıcı dosyasını yeniden okumadan kopyalar; `create_profile_engine` bağımsız GGUF/Transformers/API motoru oluşturur. `TeamCoordinator(config).run(prompt, profiles, mode='review', concurrency=2, reviewer_id=None, cancel=event, timeout_seconds=600, max_tokens=2048, on_event=callback)` sonuç sözlüğü döndürür. Olay callback’i çalışan iş parçacığından çağrılır; arayüz sinyali üzerinden ana iş parçacığına aktarılmalıdır. Sonuçlar kaynak profil, geçiş, süre, durum, gerçek çıktı ve varsa kullanım bilgisini taşır.

`src/tests/test_team_runtime.py` gerçek koordinasyonu sahte motorlarla, API isteklerini ağ kullanmayan HTTPX taşıyıcısıyla doğrular. Testler erişim anahtarı, ücretli istek, model yüklemesi veya üçüncü taraf kurulum yapmaz.

Resmî teknik kaynaklar:

- [OpenAI Responses oluşturma başvurusu](https://developers.openai.com/api/reference/resources/responses/methods/create): `max_output_tokens`, `store`, akış ve bağlam davranışı.
- [OpenAI Responses akış tüketicileri](https://developers.openai.com/api/docs/guides/migrate-to-responses#7-update-streaming-consumers): türlenmiş SSE olayları ve metin deltaları.
- [Gemini REST metin üretimi ve SSE](https://ai.google.dev/gemini-api/docs/generate-content/text-generation): resmî uç nokta, başlık ve konuşma rolleri.
- [Gemini token kullanım bilgileri](https://ai.google.dev/gemini-api/docs/generate-content/tokens): girdi, çıktı, önbellek ve düşünme tokenlerinin ayrımı.

OpenAI isteklerinde `store=false` kullanılır. Bu, yanıtı sonradan API’den almak üzere saklamayı kapatır; sağlayıcının tüm günlük/veri tutma politikasını veya sıfır veri tutmayı tek başına garanti etmez.
