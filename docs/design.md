# Arayüz tasarım notları

5 Ekim 2026 güncellemesi. Native Qt uygulaması korunur; internetten alınan tasarım rehberleri için bir web arayüzüne geçilmedi.

## Araştırılan kaynaklar

[Lovable — Prompting best practices](https://docs.lovable.dev/prompting/prompting-one), [v0 — Text Prompting](https://v0.app/docs/text-prompting) ve [Vercel — Web Interface Guidelines](https://vercel.com/design/guidelines) yeniden incelendi. Bileşenleri tek tek tarif etme, gerçek içerikle çalışma, tutarlı yerleşim ve klavyeden erişim yaklaşımı Qt arayüzüne uyarlandı. Superdesign ve Refero istem örnekleriyle birlikte değerlendirildi; buradaki web teknolojisi önerileri kurulmadı.

Bu turdaki tasarım yönü: grafit zemin `#1b1d23`, sidebar `#15171c`, kart `#24272f`, yazma alanı `#282b34`, yazı `#ececf1`, soluk lavanta vurgu `#c9bcec`. Kartlarda tek düz yüzey, yazma alanında 20 px köşe, seçili satırlarda nötr kontrast kullanılır. Uzun Markdown yanıtlarında gerçek Qt metin bloklarına satır/paragraph aralığı uygulanır. Küçük pencerede karşılama alanının dikey boşlukları azalır.

İşlevsel eklemeler: başlık/mesaj araması, proje içindeki eşleşmeleri açma, sohbet sabitleme, tüm sohbeti Markdown kaydetme; yerelde saklanan, düzenlenebilen ve silme sonrası geri alınabilen istem kütüphanesi. Kütüphane mevcut taslağı korur; eklediği istemi kendiliğinden göndermez. `Ctrl+K` kütüphaneyi, `Ctrl+Shift+F` sohbet aramasını açar. Sohbet adı ve istem düzenleyicisi aynı pencerenin içinde açılır.

[Superdesign — UI Design Prompts](https://superdesign.dev/blog/ui-design-prompts): tasarım isteminde hedef, yerleşim, görsel sistem ve durumların belirlenmesi; tutarlı bir tasarım bağlamının korunması. Buradaki istem örnekleri masaüstü uygulamasının ihtiyaçlarına uyarlandı.

[Refero — Design Prompts](https://styles.refero.design/ai-agents/v0-design-prompts): ekranın, içeriğin ve etkileşim durumlarının tarif edilmesi; oluşturulan görünümün mevcut bileşenler ve erişilebilirlikle birlikte değerlendirilmesi.

[Microsoft HAX](https://www.microsoft.com/en-us/haxtoolkit/ai-guidelines/): insan-AI etkileşimi için rehberler. Bu projede önerileri ölçülmüş sonuç gibi sunmamak, kullanıcıya seçim ve kontrol vermek ilkeleri benimsendi.

[UI Prompt Library — Settings Pages](https://uipromptlibrary.com/resources/app-ui-prompts-for-settings-pages/) ve [AI Workflow Builder](https://uipromptlibrary.com/ai-workflow-builder-prompts/): belirli ekran görevlerini, kontrol hiyerarşisini ve boş/hata durumlarını tarif eden örnekler incelendi. Bu uygulamada ayar sayfaları beş başlık altında düzenlendi, MCP satırları küçük eylemlerle düzenlendi ve görev ekranına boş durum eklendi.

[UIPrompt](https://uiprompt.app/): renk, yazı, boşluk ve bileşen bağlamını birlikte tarif etme yaklaşımı incelendi. Native Qt’ye uyarlamada nötr yüzeyler, 12–13 px ayar yazıları, 28–32 px küçük kontroller, 16–18 px SVG ikonlar ve tek soluk mor vurgu kullanıldı. Bu kaynak web framework’ü kurma talimatı olarak uygulanmadı.

[Refactoring UI](https://refactoringui.com/): arayüz hiyerarşisi ve tasarım örnekleri incelendi; kitap içeriği satın alınmadı. Birincil Kaydet eylemi sağ alta alındı, ikincil eylemler küçültüldü ve açıklamalar kısa tutuldu.

## Uygulanan düzen

- Ana ekranın vurgu rengi soluk mor; yüzeyler nötr koyu. Yoğun renk ve gereksiz çerçeve azaltılır.
- Yazma kutusunun ekleme menüsü kompakt liste satırlarıdır: küçük SVG, kısa ad, ikincil açıklama, varsa durum ve yön oku. Web ayrıntıları ikinci listede açılır.
- Ayarlar ana pencerenin içinde, karartılmış arka plan üzerinde açılır; ayrı işletim sistemi penceresi yoktur. Solda küçük navigasyon, sağda içerik kullanır. Ana sohbet sidebar’ına ayar sayfaları eklenmez.
- Model kartları aileye göre gruplanır; kuantizasyon/boyut aynı karttaki seçicide değişir. Tek bir İndir/Kullan eylemi seçili sürüme bağlıdır.
- Donanım profili üstte görünür. GPU adayı, RAM + GPU, CPU + RAM veya bellek sınırında etiketleri tahmin olarak sunulur. Ayrıntı ve kalite uyarısı tooltip’te bulunur; düşük bit uyarısı kartta da görünür.
- Boş, yüklü, seçili ve indirme durumları açıkça ayrılır. İndirilmeyen varsayılan modele “Seçili” etiketi verilmez.

## Sonraki tasarım değişiklikleri için istem

```text
Kayriva için native PySide6 masaüstü arayüzünü geliştir.
Kullanıcı yerel modellerle sohbet eder, proje dosyaları ve MCP araçlarıyla çalışır.
Koyu nötr yüzeyler, tek soluk mor vurgu, küçük tutarlı SVG ikonlar kullan.
Ana sidebar yalnızca sohbetler ve açılır projeler içerir.
Ayarlar ana pencerenin içinde, soldan gezinilen beş bölümlü bir modaldır.
Başlık çubuğu olan ayrı pencere oluşturma; Esc ve dış alanla kapanmayı koru.
Sayfalar: Genel, Modeller, Bağlantılar, İş bölümü, Kullanım.
Kullanımda Anlık hız grafiği ve ölçülen/tahmini ayrımı; geçmişte dönem seçicileri, günlük grafik ve model tablosu kullan.
Model seçicisinde arama ve kısa model satırları sun; yüklü model yoksa bir model etkinmiş gibi gösterme.
Donanım ve işlem onayı modalını aynı native pencerenin içinde aç.
CPU seçeneklerini algılanan sınırla, katman ve bağlamı yerel model metadata’sıyla sınırla.
İş bölümünde asistan adı, rol ve talimatlar kullanıcı tarafından ayarlansın.
Ekleme menüsünde büyük buton kutuları yerine kısa liste satırları kullan.
İleri seçenekleri kullanıcı ilgili satıra bastığında göster.
Model ailesini bir kartta tut; kuantizasyon ve boyutu seçicide sun.
Donanım önerilerini tahmin olarak etiketle; ölçülmemiş hız veya kesin uyum yazma.
Mevcut gerçek işlevleri koru; çalışmayan özellikleri menüye ekleme.
Boş/yüklü/seçili/indirme/hata durumlarını ve klavye odaklarını değerlendir.
Kısa Türkçe metinler, 8–10 px küçük kontrol ve 14–16 px panel köşeleri kullan.
Sohbet başlamadan görünen animasyonu yanıt üretimi sırasında durdur.
```

## Proje, bellek ve araştırma düzeltmeleri

Proje satırları özel Qt delegate ile çizilir: klasör simgesi, sağda açılma işareti, 20 px sohbet girintisi, 36 px satır, 7 px yuvarlak seçim alanı. Native branch seçiminin sol kenarda renk şeridi oluşturması engellendi. Kaydırma çubukları 11 px genişliğinde, iç marjı sıfır; görünen tutamağın merkezi tıklanabilir alana denk gelir.

Bellekteki modelin otomatik yükleme bütçesi korunur, anlık boş alan ayrı görünür. Araştırma kapsamı ana pencere içinde üç küçük seçiciyle ayarlanır. Kaynaklar modalı başlık/site araması, okunan sayfa ile arama özeti ayrımı, önizleme ve Kaynağı aç eylemi sunar. Aynı bağlantılar birleştirilir; site çeşitliliği önceliklidir.

## 2 Kasım 2026 · Kütüphane ve araç akışları

Yüzey modu Operate: yerleşik koyu grafit/lavanta düzen korunur. Model sayfasında düz `#242832` yüzey, 14 px köşe, 15 px model adı, 12 px özellik satırı ve küçük eylemler kullanılır. Seçim ve arama aynı yerde kalır; başlıktaki yinelenen üç nokta menüsü kaldırılır. Ayarlara sol alt köşedeki SVG simgesinden ulaşılır. Karşılama ekranındaki başlık öncesi küçük slogan satırı kaldırılmıştır.

Model kütüphanesi yayıncı sekmeleri, ad/kuantizasyon araması, yüklü/önerilen durum seçicisi ve kullanım amacıyla süzülür. Boyut ve kapasite kontrolleri istendiğinde açılan iki slider'dır. Düşük/orta/yüksek/çok yüksek/ultra sınıfları sırasıyla ≤2/≤5/≤10/≤20/>20 GB model dosyası içindir; kalite puanı veya ölçülmüş çalışma hızı değildir. Dosya boyutu filtresi bağımsızdır. Özellik filtreleri katalog metadata'sını kullanır; isimden görsel yeteneği uydurulmaz. Web araştırma ve metin dosyası incelemenin Kayriva araçlarıyla sağlandığı açıklanır.

Görsel mimari etiketi tek başına çalışan görsel destek iddiası değildir. Eşleşen mmproj gerekliliği görünürdür; projektör için ayrı, isteğe bağlı indirme eylemi sunulur. Projektör indirildiğinde etkin sohbet modeli değişmez. Genel ayarlarda eşleşen projektör dosyası, bellek yaklaşımı ve uzun çalışmanın tur/süre sınırları bulunur. Sınıra ulaşan görev tamamlandı diye gösterilmez.

Yerel model ekleme, ana pencerenin içindeki odaklı bir diyalogdur. Dosya, klasör ve yapıştırılan yol aynı doğrulamaya gider; motor dosyaya göre belirlenir. Büyük/küçük harf GGUF uzantıları ve Tüm dosyalar seçimi korunur. Hatalı yol diyalogu kapatmaz, düzeltilebilir açıklama gösterir. İçe aktarılan modeller kopyalanmaz; yolları hatırlanır ve hızlı model seçicisinden yeniden seçilebilir.

Katalog yenilemesi arayüzü bloke etmeyen ve durdurulabilen bir işlemdir. Mevcut kütüphane bağlantı hatasında korunur. Model indirme kontrolü, indirildi/seçili durumu ve güncel bağlantı metadata'sı birbirinden ayrılır; hiçbir bağlantı için “hiç bozulmaz” sözü verilmez.

Bağlantılar sayfasındaki Eklenti kütüphanesi, bağımsız MCP araçlarını erişim ve gereksinimleriyle sunar. Başka uygulamalara özel eklentilerin doğrudan taşınabildiği iddia edilmez. GitHub proje başlığından, proje menüsünden ve dosya alanından açılır; proje menüsü tıklanan klasörü geçirir. Her iki akış da aynı pencerenin içindeki diyalog desenini kullanır.

## 2 Kasım 2026 · Sidebar ve seçim kontrolleri

Ana sidebar'da grafik dünya korunur; gezinme artık üç açık gruptur: yeni sohbet ve arama, projeler, sohbet geçmişi. Yeni sohbet 36 px yüksekliğinde tek bir satırdır; `Ctrl+N` kısayolu sağda görünür. Proje ekleme, aç/kapat ve GitHub eylemleri sürekli görünür; fareyle üzerine gelme zorunluluğu yoktur. Ayarlar sol altta adı ve simgesiyle bulunur.

Proje ve sohbet satırları aynı native delegate ile 36 px ritimde çizilir. Projelerin klasör simgesi, sohbet adedi ve sağda açılma işareti vardır. İç sohbetler 20 px girinti ve küçük konuşma simgesiyle ayrılır; sabitlenmiş sohbetlerde iğne simgesi korunur. Seçim `#303542`, hover `#22262f`; odak 1 px lavanta çizgidir. Eski native seçim şeridi kullanılmaz. Bir konuşma açıldığında seçim yalnızca onun satırında kalır; liste yenilendiğinde proje içindeki seçili sohbet kaybolmaz.

Açılır seçenekler, native klavye davranışını koruyan `ChoiceBox` üzerinden okunur satırlar ve en fazla on görünür seçenekle açılır. Girdi yüzeyleri nötr grafittir; odak ve seçim lavanta ailesindedir. Ana `QPalette` de aynı renklere taşındığından işletim sisteminin varsayılan yeşil seçimi arada görünmez. Model markaları, yatay kaydırma okları yerine aranabilir ve yüksekliği sınırlı bir seçim listesinde gösterilir. 940 px pencere genişliğinde arama ve amaç filtresi kullanılabilir kalır; karşılama alanı dikeyde daha sıkı yerleşir.

[Prompts.chat](https://prompts.chat/) ve [Get Prompt Library](https://getpromptlibrary.com/) için incelenen görev gruplama, arama ve doğrudan eylem yaklaşımı burada masaüstü gezinmesine uyarlandı. Site görünümü veya web kart ızgarası kopyalanmadı. Kayriva'nın koyu grafit/lavanta yüzeyleri ve kendi çizgi ikonları korundu.

Doğrulama: kişisel veri içermeyen geçici bir çalışma alanında 1200×800 ve 1280×850 masaüstü, 940×680 kompakt pencere; karşılama, proje içi sohbet, model kütüphanesi ve genel ayarlar gözle incelendi. Proje seçimlerinin yenilemede korunması, iki listenin aynı anda seçili görünmemesi, kalıcı proje eylemleri ve native açılır listelerin ok tuşları ayrıca test edilir.

## İlk genel beta · Dil ve güncellemeler

Varsayılan arayüz İngilizcedir; Genel sayfasındaki English/Türkçe seçimi Kaydet ile hemen uygulanır; açık arayüz nesneleri korunur. Çeviri, yalnızca uygulamanın bildiği sabit metinleri ve sınırlı runtime şablonlarını kapsar. Kullanıcı mesajı, model çıktısı, dosya yolu ve özel MCP adı çevrilmez. İngilizce ve Türkçe ondalık bellek gösterimi kendi nokta/virgül biçimini kullanır.

Altıncı ayar sekmesi kısa **About / Hakkında** adını taşır; sayfa başlığı **About & updates / Hakkında ve güncellemeler** olur. Sürüm, platform, yapılandırılmış GitHub kaynağı ve iki tercih görünür: başlangıç kontrolü ve otomatik indirme. Kontrol ikincil eylemdir; doğrulanmış güncellemenin indirilmesi/yeniden başlatılması lavanta birincil düğmeyle yapılır. Ağ ve 404 hataları aynı sayfada açıklanır; açılışta hata modalı çıkmaz. Uzun sürüm notlarında sayfanın kaydırılabilirliği korunur.

Otomatik indirme, kurulum için otomatik kapanma anlamına gelmez. Görünür yeniden başlatma eylemi; görev, indirme, taslak, eklenmiş dosya ve kaydedilmemiş editör değişikliği varken bekler. Kaynak koddan çalışmada başlangıç kontrolü ve otomatik kurulum kapalıdır. Arayüz 940×640 ve 1200×800 boylarında iki dilde, uzun sürüm notu ve boş/yayınlanmamış kaynak durumlarıyla incelendi. Native Python dosyaları için tasarım taraması yalnız regex kurallarını çalıştırabilir; kontrast ve taşma incelemesi ekran görüntülerinde ayrıca yapılır.


## Dil, kapasite seçimi ve eklenti kütüphanesi · 2 Kasım 2026

Çevrilecek arayüz metinleri kaynak anahtarlarına bağlıdır. Dil değişimi açık sohbeti, taslağı, özel talimatları, dosya içeriğini veya filtre kimliklerini yeniden oluşturmaz. Form satırları dar pencerede sarılır; alanlar yatay taşmaz. GPU katmanları Otomatik onayı, kaydırıcı ve sayı alanıyla ayarlanır; üst sınır seçili modelden okunur. Genel açılır listeler sınırlı yükseklikte kaydırılır.

Eklenti listesi alfabetik gerçek adları gösterir: Filesystem, Playwright, MarkItDown ve diğer MCP adları çevrilmez. İkinci satır kısa alan etiketidir. Tümü / Yerel / Uzak / Eklenenler sekmeleri bağlantı kapsamını, alan seçimi kullanım alanını filtreler. Arama, yayıncı ve açıklamaları da kapsar. Sağ tarafta yayıncı, bağlantı türü, açıklama, erişim kapsamı ve gereksinimler bulunur. Ayrıntılar kaydırılabilir; kaynak ve kurulum eylemleri sabit alt sırada kalır. Boş arama sonuçları kurulum başlatamaz. Katalog 35 bağlantı içerir.

## 3 Kasım 2026 · Yazma alanı ve canlı işlem akışı

Yazma alanı 13 px metinle içeriğe göre büyür; pencere yüksekliğinin yaklaşık %46’sında, en fazla 440 px’de kaydırmaya geçer. Panodan görsel ve yerel dosya ekleme, sürükleyip bırakma ve kaldırılabilir küçük önizlemeler aynı akıştadır. Geçmişteki kullanıcı mesajları eklerin bütün çıkarılmış metnini balona doldurmaz; asıl içerik model girdisinde korunur.

İşlem ayrıntıları, sabit boylu ikinci bir kaydırma kutusu yerine sohbetin içinde doğal bir akış oluşturur. Çalışma boyunca açık kalır; gerçek araçların argüman ve sonuçları tek satırdan genişletilir. Bekleme bildirimleri aynı aşamada güncellenir. Durdurulan son yanıtın yanında Devam et eylemi bulunur.

Marka seçicinin tetikleyicisi düzenlenemez; arama sınırlı yükseklikteki açılır listenin içindedir. Proje, model ve ek seçicileri masaüstü portalına bağlı kalmayan Qt dosya listesini kullanır; dosya adı alanı boş başlar. Yerel metin editörünün Önizleme eylemi Markdown’ı görüntüler; kaynak metni değiştirmez.

## 3 Kasım 2026 · Beta 2

Canlı akıştaki açıklamalar modelin kullanıcının isteğine verdiği gerçek ara mesajlardan gelir; sabit bir yaklaşım metni eklenmez. Gerçek araç olayları, doğal ara bilgilendirmeler arasında açılır işlem gruplarında toplanır. Grup → araç → sınırlı argüman/sonuç olmak üzere iki ayrıntı düzeyi bulunur; bütün fazlar sürekli uzun bir liste olarak açılmaz. Çalışan son aşama grubun altında görünür. Beceri/entegrasyon adı yalnız gerçek okuma/çağrı olayından gelir. Bu açıklamalar modelin özel düşünce zinciri değildir.

Devam eyleminin görünürlüğü tüm konuşmanın son mesajına göre belirlenir; yeni bir kullanıcı mesajı veya tamamlanan yanıt önceki durdurulmuş yanıtın düğmesini gizler. Geçmiş yüklenirken aynı kural uygulanır.

Görsel küçük resimleri hem taslakta hem geçmiş mesajında tıklanabilir. Açılan yerel görüntüleyici sığdırma, 1:1 ve sınırlandırılmış yakınlaştırma sunar. Küçük görseller hazırlama aşamasında büyütülmez. Kütüphanenin üç yönetim sekmesi MCP, Uygulamalar ve Beceriler'dir. Kurulum alt satırı ayırıcıdan 18 px iç boşlukla ayrılır; dar görünümde eylemler ayrı satırlardadır.

## Model listesi ve proje bağlamı

Model kitaplığının varsayılan görünümü tek tek varyantlardır. Aynı model ailesinin farklı kuantizasyonları ayrı, yaklaşık74px satırlarda görünür; isteğe bağlı Aileler görünümü gruplanmış kartları korur. Sayaç varyant ve aile sayılarını açıkça ayırır. Arama/durum/görünüm bir satırdadır, marka/amaç/boyut seçicileri Filtreler arkasındadır. 940×640 pencere testinde model alanı içerik yüksekliğinin %76’sını kullanır.

Yazma alanının üstündeki bağlam satırı seçili projeyi, bu bilgisayarı ve proje dosyaları eylemini gösterir. Proje içinde yeni sohbet açıldığında proje korunur; Projesiz sohbet seçimi aynı taslağı koruyarak bağımsız sohbet açar. İşlem sürerken proje değiştirilemez.

## 22 Aralık 2026 · IDE tarzı sohbet, kod kartları ve alt sabit yazma çubuğu

*[Updated → New palette & block-segmented renderer]* Önceki `#1b1d23` / `#15171c` / `#282b34` grafit tonları ve tek `QTextBrowser.setMarkdown()` yanıt yüzeyi yerine daha net, kodlama-ajanı odaklı obsidyen-slate sistemi benimsendi:

- **Renk sistemi:** ana tuval `#111318`, sidebar `#0d0f13` (`#1e222c` ayırıcı), yükseltilmiş kartlar `#171a22`, yazma kutusu `#181c24`, kullanıcı balonu `#1f2431`, tek lavanta vurgu `#b8a6f2`, ince 8 px kaydırma çubukları.
- **Kod blokları (`CodeBlockCard`):** dil etiketli çit blokları (` ```cpp `, ` ```python `, ` ```rust ` vb.) bağımsız kartlarda açılır; dil rozeti, satır sayısı, tek tık **Kopyala** düğmesi ve çok dilli `CodeHighlighter` içerir. Akış sırasında kapanmamış çitler de canlı karta dönüşür ve widget'lar yeniden kullanılır.
- **Tablolar ve tipografi:** `markdown_to_html` güvenilmeyen metni önce HTML'den kaçırır; GFM tablolarını koyu `#151821` / `#1c212e` başlık ve ince `#2a3142` çizgilerle çizer; başlık, liste ve satır içi kod boşluklarını dengeler.
- **Kodlama akışı:** `Message` içine `Görev planı` kartı (`planCard`) ve dosya yazma/düzenleme araçlarından sonra açılan `dosya düzenlendi · İncele` çubuğu (`changedFilesBar`) eklendi.
- **Alt sabit yazma alanı:** altındaki yinelenen kısayol satırı yer tutucuya taşındı; `Plan`, `Derin düşünme` ve `Araçlar` hızlı aç/kapa düğmeleri yazma kutusu araç çubuğuna yerleştirildi.

## Changelog

- **2026-12-22 — Wave 20 UI redesign:** Appended the obsidian-slate palette, `CodeBlockCard`, GFM table/prose HTML formatter, `planCard`/`changedFilesBar`, and docked composer quick-pill notes (preserving all prior design sections).
- **2026-12-22 — Wave 21 nested live log & Families-default Models:** Documented the deduplicated color-coded nested `ActivityDetails` tree (zero collapse gap), subtle `#232938` Markdown dividers, `Aileler` default view with `model_sort` and balanced quant selection, and obsidian-slate `ProjectItemDelegate` sidebar indicator.
- **2026-12-22 — Wave 22 split-screen SidePane & Overview menu:** Added the collapsible right-hand `SidePane` (`Ctrl+\`, `#0f1218` surface) supporting `.md`, `.ipynb`, `.pdf`, `.csv`/`.tsv`, images, syntax-highlighted code, Git diff `İnceleme`, and quick-open `LauncherTab`, paired with top-right **Genel bakış** popover.
- **2026-12-22 — Wave 23 docked OverviewCard & monochrome SidePane:** Replaced OS `QMenu` with in-app `OverviewCard` (`#151821`, `+added`/`-removed` semantic diff counts, task count pill), switched `SidePane` icons to monochrome `#8f98ad`, and replaced default tab close button with custom transparent `sideTabClose`.
- **2026-12-23 — Wave 33 `kayriva-desktop` typography, dropdowns & buttons (`Inter` v4.1 + `JetBrains Mono`):** Researched Linear, Zed, Raycast, Cursor, v0.app, superdesign.dev, and refero.design dark-mode patterns alongside `impeccable` (`typeset.md`, `craft-floor.md`). Self-hosted official OFL static TTFs (`Inter-Regular/Medium/SemiBold.ttf` v4.1 + `JetBrainsMono-Regular.ttf`, all verified `6/6` Turkish Unicode glyphs) via `include_bytes!`. Unified all 21 `pick_list` calls behind `theme::styled_pick_list` (`12.5 px`, `[6, 10]` padding, `#171b26` elevated trigger, soft drop shadow, subtle lavender-tint selection instead of solid bright fill). Shortened model variant dropdown labels via `compact_variant_label` so they never wrap onto 2 lines. Upgraded Settings to right-aligned `form_row`s, segmented tab bars (`Genel`, `Nasıl kullanılır`), `mono_pill_style` slider readouts, `secondary_button_style`, and uniform `.size(13)` on all `text_input`s.
- **2026-12-23 — Wave 34 smooth typography (`Plus Jakarta Sans`), Remote GPU modal, full-size system prompt, and Python parity pass:** *[Updated → Smoother UI typeface]* Replaced `Inter` with official OFL static **Plus Jakarta Sans** (`Regular/Medium/SemiBold`, ~380 KB total, `6/6` Turkish glyphs) and switched slider readout badges (like `"Otomatik"`) from monospace to `FONT_UI_MEDIUM`. Refined `pick_list` (`9 px` radius, `13 px` arrow, `10 px` menu radius, deeper shadow, softer tint). Moved Remote GPU `+ Sunucu ekle` into a real centered modal dialog over Settings with `Colab defterini aç`, `Yolu kopyala`, JSON `Doldur`, `Vazgeç`, and `Kaydet`. Upgraded `Sistem istemi` to a full-width `170 px` multi-line `text_editor` with character count. Aligned `Modeller` (`+ Yerel model ekle`, `Sıfırla`, `Amaç` filter, capability badges), `Bağlantılar` (3 segmented tabs backed by real 35-item `extensions/catalog.json`), and `İş bölümü` (toolbar, collapsible profile editor with conditional API/remote fields, member checkboxes, and `MCP görev köprüsü`).
- **2026-12-23 — Wave 35 nested live activity log with color-coded file logos & realistic period-filtered Usage:** Upgraded chat activity rendering to an Antigravity-style 3-level nested collapsible tree (`ActivityRoot` → `ActivityGroup` → `ActivityEntry` with `>` expandable details, zero collapse gap) using new color-coded file-type SVG icons (`.rs` orange, `.py` teal, `.json` amber, `.md` sky, `.toml`/`.yaml` violet, `.ts`/`.js` yellow), `#L1-120` line ranges, and `+N -M` diff counts. Upgraded `Ayarlar → Kullanım` with segmented period tabs wired to real UTC ISO cutoffs, Turkish thousand separators (`93.800`), clean model basenames, `tok/s` speed, live session telemetry + Linux `/proc/meminfo` RAM readout + **Son üretimler** table under `Anlık`.
