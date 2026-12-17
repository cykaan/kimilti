# kımıltı yol haritası

## Yapıldı
- [x] Taşıma, döndürme, ölçekleme; menteşe (pivot), yumuşatma, tekrar, git-gel
- [x] Kare kare önizleme resmi (PNG)
- [x] Yol boyunca hareket: noktalardan geçen yumuşak eğri, sabit hız, `kapalı` döngü, `dön` ile yöne bakma
- [x] Hareketli önizleme: döngüde oynayan GIF (`--gif`), ek kütüphane olmadan
- [x] Kamera hareketi: kameralar yolda gezer, `bak` ile bir nesneyi/noktayı izler, `--camera` ile önizleme o kameradan
- [x] sculta-tr ile tek adım: `kimilti build model.sculta hareket.kpr` ya da tek `.kimilti` dosyası
- [x] Hazır hareketler: `zıpla`, `salla`, `titre`, `nabız`
- [x] Birden fazla animasyon: `klip ad` bölümleri ayrı glTF animasyonları olur; `--clip` ile önizleme
- [x] Esnek deri (skinning): `kemik` + `deri`; otomatik ağırlıklar, standart glTF deri (Blender/Unity/Godot okur)
- [x] Yürüyüş döngüsü: `yürü` — iki bacak sırayla, kollar karşıt, gövde ayak yerde kalacak kadar iner kalkar
- [x] Diz ve dirsek: `dizler=`, `dirsekler=` — salınan bacağın dizi bükülür, dirsekler hafif kırık
- [x] Koşu ve dönüş: `koş` (havada kalınan an) ve `yürü yol ...` ile yol boyunca dönerek ilerleme
- [x] Art arda hareket: `devam` — hareket bir öncekinin bittiği yerden ve yönden başlar
- [x] Yumuşak geçiş: yürüyüşten koşuya (ve geri) hız sıçramadan değişir
- [x] Müziğe göre zamanlama: vuruşla zaman (`4v`), `tempo`, `--muzik sarki.mp3|wav` ile tempo ve ilk vuruşu bulma (backbeat ile doğru tempo düzeyi), `kimilti tempo`
- [x] Davula uyma: `davula` — hareket şarkının her bas davul vuruşunda, vuruşun gücüyle
- [x] İskelet zinciri: `bağla çocuk -> ebeveyn`; ölçekli parçalarda bükülme (shear) olmadan, menteşeler parçanın kendi şekline göre
- [x] Merdiven ve eğim: yolun yüksekliği zemin olur, `basamak=` ile basamaklar; ayaklar bastığı yerde kaymadan durur, gövde dik kalır
- [x] Şarkının bölümleri: `coşku` — hareket nakaratta büyür, sakin kısımda küçülür
- [x] Oyun karakteri: `figür` satırı ve tek kelimelik 12 hareket (`bekle`, `vur`, `savur`, `tekme`, `savun`, `sarsıl`, `öl`, `çömel`, `atla`, `yuvarlan`, `selamla`, `al`)
- [x] Üst üste bindirme: yürürken vurma, koşarken ya da havada savurma; bacaklar kendi işine devam eder
- [x] Dört ayaklılar: at, kurt — `yürü`, `tırıs`, `koş` (dörtnal) ve `saldır`, `şahlan`, `ye`, `ulu`, `öl`...; rampa ve merdivende de ayaklar yere basar
- [x] Hazır karakterler: `figür adam: otomatik` — iskeletli tek parça modeller (Mixamo vb.) bütün hareketleri oynar
- [x] Aksiyon hareketleri: `nişan-al`, `ateş`, `gerile`, `yanla`, `tırman`, `yüz`; geri çekilirken ya da yanlarken ateş etme
- [x] Godot: klipler Godot 4.5'te açılıp poz poz karşılaştırıldı; `klip yürü, döngü` orada kendiliğinden döner; `ateş 4` ile seri ateş
- [x] `yuvarlan, yerinde`: oyunun taşıdığı karakter için; klipler Rustreal'in kendi koduyla da oynatılıp karşılaştırıldı
- [x] Günlük hareketler: `otur`, `kucakla`, `kullan`, `it`, `çek`, `sinsi`, `fırlat`, `iç`, `kutla`, `doğrul`
- [x] Oturma: `otur`, `otur, döngü` (nefes), `kalk`; istenen yükseklikte ya da yerde bağdaş; `bekle` ile uç uca bağlanır
- [x] Klip bilgisi `.glb` içinde: döngü mü, ayakların hızı, önü, adım süresi, oturma yüksekliği (`extras.kimilti`)
- [x] `kimilti convert karakter.fbx -o karakter.glb`: hareket eklemeden çevirir
- [x] Mixamo karakterleri: `.fbx` model, kaplamaları ve kemikleriyle `.glb` olur
- [x] Mixamo: `.fbx` dosyasındaki animasyon doğrudan oynar (`oyna "dans.fbx"`)
- [x] Silah çekme ve şarjör: `silah-çek`, `kılıfla`, `kuşan`, `doldur`; tabanca belde, tüfek sırtta, kılıç yanda
- [x] Silah tutuşları: `duruş` ile tabanca, tüfek, kılıç, kılıç-kalkan, yumruk; beklerken, koşarken, yana giderken
- [x] Yön klipleri: `yön yürü koş, hepsi`; önüne bakarak yana, geriye ve çapraz yürür, koşar
- [x] Dönüş klipleri: `dönüş bekle yürü koş, sol sağ`; olduğu yerde adım adım, yürürken ve koşarken eğilerek
- [x] Geçiş klipleri: `geçiş yürü -> koş`; adımlar sürer, ayaklar kaymaz
- [x] Dört ayaklılarda animasyon taşıma: geyiğin koşusu ata, kurdun uluması köpeğe; bacak kemikleri ayrı olsa da
- [x] Animasyon taşıma: `oyna "dans.glb"` ile başka modelin animasyonunu oynama
- [x] Sıkıştırılmış modeller: meshopt ve küçültülmüş sayılar (`KHR_mesh_quantization`) okunurken açılır
- [x] Gerçek renkli önizleme: kaplamalar, yumuşak gölge, pürüzsüz kenarlar, resme göre seçilen 255 renk
- [x] Sarkan parçalar: `sarkan` ile pelerin, saç, kuyruk, kulak, bayrak; rüzgâr
- [x] Bakış ve tepki: `izle`, `konuş ..., elleriyle`, `evet`, `hayır`, `omuz-silk`; vurulan yüzünü buruşturur
- [x] Yüz ve eller: `göz-kırp`, `konuş "..."`, `ifade`, `el`; parmaklar tuttuğunu kavrar
- [x] İskeletli hayvanlar: `figür at: otomatik`, altı ayrı kemik adlandırması, üstüne binme
- [x] Binicilik: `bin at`, `in at`, eyerde dövüş, attan düşme
- [x] Silahlar: hedefe değen ve blokta duran kılıç, `sapla`, kalkan, ok ve yay (`ok-at`)
- [x] İkili dövüş: `vur eda`, `tekme`, `savur`, `ittir`, `yere-ser`, karşılıkları ve vuruş anları (`hits`)
- [x] Kenarda asılma ve yana gitme, direğe ve ipe tırmanma: `asıl`, `yanla duvar`, `tırman ip`, `in`
- [x] İki figür birlikte: `el-sık`, `çak`, `kaldır`; bir dosyada birden çok iskelet
- [x] Parkur: koşarken duvar aşma, `kay`, yüksek kenara tutunup çıkma; kapı geçerken kenara adım
- [x] Duvar aşma ve üstüne çıkma: `aş`, `çık`; kapıyı çekerek açma, çekmece
- [x] Kapı, sandık, kol: `aç` ve `kapat`; nesne menteşesinden döner, el üstünde kalır
- [x] Eşya tutma: `tut`, `bırak`, `fırlat top`; tutarken yürüme, oturma, savurma

## Sırada (fikirler)
1. **Sesli önizleme** — şarkıyı önizleme videosuna ekleme.
