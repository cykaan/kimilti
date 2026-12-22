# kımıltı — rehber / full guide

Kısa hâli [README](../README.md)'de. Bu sayfada dilin, örneklerin ve seçeneklerin hepsi var. / Every motion, example and option.

**Sculta-TR sahnelerine kısa bir metinle hareket ekleyen küçük, başsız (ekransız) animasyon aracı. Yapay zekâ ajanları için.**
*A tiny headless tool that adds keyframe motion to `.glb` scenes from a short script, made for AI agents.*

kımıltı, [Sculta-TR](https://github.com/cykaan/sculta-tr)'nin (aslı: [wrong-nebula/forma](https://github.com/wrong-nebula/forma)) yanında çalışır.
Forma ile yalnızca `.glb` dosyaları üzerinden konuşur, onun kodunu içermez.

![kımıltı ile hareketlendirilmiş bir sahne / a scene animated with kımıltı](../examples/kos_tur.gif)

> Bu projenin eski adı **kipir**'di. Eski `kipir` komutu 1.0 sürümünde kaldırıldı; `kimilti` yazın.
> *Formerly called kipir. The old `kipir` command was removed in 1.0; use `kimilti`.*

**Kurulum / Install:** hazır program (Windows, macOS, Linux): [son sürüm / latest release](https://github.com/cykaan/kimilti/releases/latest),
ya da Rust ile / or with Rust: `cargo install --git https://github.com/cykaan/kimilti` ·
**Canlı örnekler / Live examples:** [cykaan.github.io/kimilti](https://cykaan.github.io/kimilti/) ·
**İlk deneme / First try:** `kimilti demo` bir klasöre hazır bir model, değiştirebileceğiniz bir metin ve sonucunu yazar (`hero.html` tarayıcıda açılır).
*It writes a model, a script to change and the result into a folder. The language with English words only: `kimilti spec --en`.* · Katkıya açık /
contributions welcome: [CONTRIBUTING.md](../CONTRIBUTING.md).

Tek adımda (model + hareket; `sculta` programı PATH'te olmalı ya da `--sculta` ile verilmeli):

```sh
kimilti build examples/hazir.kimilti -o hazir.glb --gif hazir.gif        # tek dosya: model, '--- hareket ---', hareket
kimilti build examples/robot.sculta examples/robot_klipler.kpr -o robot.glb
```

kımıltı, Forma'yı ayrı bir program olarak çalıştırır ve yalnızca onun yazdığı `.glb` dosyasını okur; iki proje birbirinin koduna bağlı değildir.

İki adımda:

```sh
sculta eval --scene -o oda.glb examples/oda.sculta
kimilti anim oda.glb examples/oda.kpr -o oda_hareketli.glb -p onizleme.png --gif onizleme.gif
```

```
süre 4
kapi2: döndür z 0 -100, 0.5..2, yumuşak, git-gel, menteşe=(1.05, 2.9, 0)
pervane: döndür z 360, 0..1, tekrar
top: git (0,0,0) (0,0,1.2), 0..0.5, yavaşla, git-gel, tekrar
masa: ölçekle 1 1.15, 3..4, sek, menteşe=alt
```

- Çıktı standart glTF animasyonudur; Blender, Unity, Unreal, Godot ve three.js oynatır (Khronos doğrulayıcısı: 0 hata).
- Yol boyunca hareket: `araba: yol (0,0,0) (5,-4,0) (9,0,0) (5,4,0), 0..6, kapalı, dön` — noktalardan geçen yumuşak bir eğri, sabit hızla; `dön` ile gittiği yöne bakar.
- Türkçe ve İngilizce anahtar kelimeler (`döndür`/`rotate`, `git`/`move`, `ölçekle`/`scale`, `menteşe`/`pivot`).
- Forma dosyalarında koordinatlar Forma'daki gibidir (Z yukarı, metre).
- Kare kare önizleme PNG'si: ajan kendi işini görerek kontrol eder.
- İskelet zinciri: `bağla on_kol -> ust_kol` ile parçalar birbirine bağlanır; üst kol dönünce ön kol ve el de onunla döner. Koordinatlar yine sahnedeki gibi yazılır. Örnek: `examples/robot.kpr`, `examples/robot.gif`.
- Hazır hareketler: `top: zıpla 1.2, tekrar`, `tabela: salla x 25`, `kutu: titre 0.06`, `kalp: nabız 0.25, tekrar` — tek kelime, kendi biçimleriyle (nabız vuruşun başında birden büyür, sonra yavaşça söner; müzikle iyi gider). Örnek: `examples/hazir.kpr`, `examples/hazir.gif`.
- Yürüyüş döngüsü: `govde: yürü (6,0,0), 0..4, bacaklar=sol_bacak sag_bacak, kollar=sol_kol sag_kol` — bacaklar sırayla adım atar, kollar karşı bacakla sallanır, gövde her adımda ayaklar yerden kopmayacak kadar iner. `adım=` (bir tam adımın saniyesi), `açı=` (bacak açısı), `yaylan=` (iniş miktarı), `yön=` (yerinde yürürken bakılan yön) ile ayarlanır; bağlanmamış bacak ve kollar gövdeye kendiliğinden bağlanır. İki parçalı bacak ve kol için `dizler=sol_baldir sag_baldir` ve `dirsekler=sol_on_kol sag_on_kol`: öne savrulan bacağın dizi bükülür (ayak yerden kalkar), yükü taşıyan bacak düz kalır, dirsekler hafif kırık durur; `diz-açı=`, `dirsek-açı=` ile ayarlanır.
- Dönerek yürüme ve koşu: `govde: yürü yol (0,0,0) (3,-1.6,0) (6,0,0) (3,1.6,0), kapalı, 0..8, bacaklar=...` — figür noktalardan geçen yumuşak yolu izler ve gittiği yöne döner. `koş` aynı ayarları alır; adımlar daha hızlı ve uzun, dizler derin bükülür, kollar kırık sallanır ve iki ayağın da havada olduğu an olur. Düz bir yönde yürürken de figür gittiği yöne döner; `yön=` figürün kendi önünü söyler (varsayılan +X). Örnek: `examples/kos.kimilti` (klipler: `tur`, `koş`, `yuru_kos`), `examples/kos_tur.gif`, `examples/kos.gif`.
- Oyun karakteri: parçalar bir kez yazılır, hareketler tek kelimedir.

  ```text
  figür govde: bacaklar=sol_uyluk sag_uyluk, dizler=sol_baldir sag_baldir, kollar=sol_kol sag_kol, dirsekler=sol_on_kol sag_on_kol, kafa=kafa
  bağla kilic -> sag_on_kol

  klip bekle
  govde: bekle
  klip vur
  govde: vur
  klip atla
  govde: atla (1.5,0,0), yükseklik=0.6
  ```

  | Hareket | English | Ne yapar | Süre |
  | --- | --- | --- | --- |
  | `bekle` | `idle` | nefes alarak durur, döngüye uygundur | 3 s |
  | `vur` | `punch` | gerilip yumruk atar | 0.6 s |
  | `savur` | `slash` | kola bağlı silahı yukarıdan çapraz indirir | 0.8 s |
  | `tekme` | `kick` | diz çekip öne tekme atar | 0.8 s |
  | `savun` | `block` | kollarını kaldırıp korunur | 1 s |
  | `sarsıl` | `hit` | darbe alıp geri sarsılır | 0.5 s |
  | `öl` | `die` | dizleri çözülür, sırtüstü düşer, yerde kalır | 1.4 s |
  | `çömel` | `crouch` | çömelir, bekler, kalkar | 1.5 s |
  | `atla` | `leap` | çömelip sıçrar, iki ayağının üstüne iner; `(dx,dy,dz)` ile bir yere, `yükseklik=` ile boyu | 1 s |
  | `yuvarlan` | `roll` | öne takla atar | 0.9 s |
  | `selamla` | `wave` | el sallar | 1.8 s |
  | `al` | `pickup` | eğilip yerden alır | 1.5 s |
  | `kullan` | `use` | elini uzatıp kapıyı, düğmeyi, kolu kullanır | 0.9 s |
  | `fırlat` | `throw` | elindekini omzunun üstünden atar | 0.9 s |
  | `iç` | `drink` | elini ağzına götürüp içer ya da yer | 1.8 s |
  | `kutla` | `cheer` | iki kolunu havaya kaldırıp sevinir | 1.8 s |
  | `kucakla` | `carry` | iki koluyla önünde bir şey tutar; yürürken taşımak için | 1.5 s |
  | `otur` | `sit` | arkasındaki yere oturur ve oturur hâlde kalır; `yükseklik=0` bağdaş kurar | 1.3 s |
  | `otur, döngü` | `sit, loop` | oturduğu yerde nefes alıp verir | 3 s, döngü |
  | `kalk` | `stand-up` | oturduğu yerden ayağa kalkar | 1.3 s |
  | `doğrul` | `get-up` | `öl`'ün bıraktığı yerden ayağa kalkar | 2 s |
  | `tut kutu` | `hold kutu` | eğilip önündeki nesneyi alır, elinde tutar | 1.5 s |
  | `bırak kutu` | `put-down kutu` | elindekini önüne koyar | 1.5 s |
  | `aç kapi` | `open kapi` | kapıyı, sandık kapağını ya da kolu tutup açar | 1.6 s |
  | `kapat kapi` | `close kapi` | açık olanı kapatır | 1.6 s |
  | `aş duvar` | `vault duvar` | önündeki alçak duvarın üstünden ellerine basıp atlar | 1.4 s |
  | `çık duvar` | `climb-onto duvar` | önündeki duvara, kasaya tırmanır, üstünde durur | 1.8 s |
  | `kay` | `slide` | ayakları önde yere yatıp kayar, kalkar | 1.1 s |
  | `asıl duvar` | `hang duvar` | yüksek duvarın kenarına sıçrar, asılı kalır | 1.2 s |
  | `yanla duvar 2` | `strafe duvar 2` | kenarda asılıyken elleriyle yana gider | adım adım |
  | `in duvar`, `in ip` | `let-go duvar` | bırakıp yere iner; ipten kayarak iner | 1 s |
  | `tırman ip 2` | `climb ip 2` | direğe ya da ipe tırmanır, üstünde kalır | adım adım |
  | `el-sık eda` | `shake-hands eda` | iki figür el sıkışır | 2 s |
  | `çak eda` | `high-five eda` | iki figür el çakar | 1 s |
  | `sürükle eda 3` | `drag eda 3` | yerde yatan figürü omuzlarından tutup 3 m geri geri çeker | 2.1 s + yol |
  | `sar eda` | `bandage eda` | yanına diz çöküp karnındaki yarayı sarar | 4 s |
  | `kaldır eda` | `help-up eda` | yerdeki figürü elinden tutup kaldırır | 2.4 s |
  | `vur eda`, `tekme eda` | `punch eda`, `kick eda` | vuruş öbür figüre değer, o da tam o anda sarsılır | 0.6, 0.8 s |
  | `savur eda` | `slash eda` | elindeki silahı ona savurur | 0.8 s |
  | `ittir eda` | `shove eda` | iki eliyle göğsünden iter, öbürü geri sendeler | 0.8 s |
  | `yere-ser eda` | `takedown eda` | omuzlarından tutup sırtüstü yere yatırır | 1.5 s |
  | `sapla eda` | `stab eda` | elindeki kılıcı düz ileri saplar | 0.8 s |
  | `ok-at ok eda` | `shoot-arrow ok eda` | sırtından ok alır, yayı gerer, atar | 2.4 s |
  | `bin at` | `mount-up at` | dört ayaklı bir figürün sırtına çıkar, orada kalır | 2.4 s |
  | `in at` | `let-go at` | sırtından iner | 2 s |
  | `bin araba` | `get-on araba` | kapının yanından arabaya biner, sürücü koltuğuna oturur; `koltuk=yolcu` yan koltuk | 2.4 s |
  | `in araba` | `get-off araba` | arabadan iner, kapının yanında durur | 2 s |
  | `koşum araba -> at` | `hitch araba -> at` | arabayı atın arkasına bağlar; at nereye giderse araba arkasından gelir | satır, süre yok |
  | `dizgin-salla` | `shake-reins` | arabacı koltuğunda dizginleri iki kez inip kaldırır (yola çıkarken) | 1.2 s |
  | `dizgin-çek` | `pull-reins` | arkaya yaslanıp dizginleri göğsüne çeker (dururken); uzun süre verilince öyle tutar | 1.4 s |
  | `bin kizak, koltuk=ayakta` | `get-on kizak, seat=standing` | kızağın arkasına adım atar, ayakta durur, elleri tutamakta | 2.4 s |
  | `odun-kes balta 3` | `chop balta 3` | baltayı iki eline alır, başının üstüne kaldırıp önündeki kütüğe indirir, üç kez | 1.6 s, sonraki her vuruş 1.2 s |
  | `kaz kurek 3` | `dig kurek 3` | küreği toprağa sokar, kaldırır, toprağı yana atar, üç kez | 2 s, sonraki her kazış 1.5 s |
  | `tırmıkla tirmik 3` | `rake tirmik 3` | tırmığı ileri uzatıp yere koyar, yerin üstünden geri çeker, üç kez | 1.6 s, sonraki her çekiş 1.2 s |
  | `tut kova, sapından` | `take kova, by-handle` | kovayı tek eliyle sapından tutar; kova elinden dik sarkar | `tut` gibi |
  | `tut cuval, omzunda` | `take cuval, on-shoulder` | çuvalı yerden alıp omzuna koyar, bir eliyle tutar; yürürken omzunda kalır | `tut` gibi |
  | `dök kova` | `pour kova` | sapından tuttuğu kovayı önüne kaldırır, öbür eliyle dibinden tutup ağzını öne devirir, sonra geri sarkıtır | 2.6 s |
  | `bırak odun, üstüne=kutuk` | `put-down odun, onto=kutuk` | elindekini kütüğün (ya da başka bir şeyin) tam üstüne koyar | `bırak` gibi |
  | `tut elarabasi, kollarından` | `take elarabasi, by-handles` | el arabasını iki kolundan kaldırır; tekerleği yerde kalır, figür yürüdükçe önünde gider | `tut` gibi |
  | `tut sedye, birlikte` | `take sedye, together` | iki kişi uzun bir şeyi iki ucundan birlikte kaldırır, birlikte taşır | `tut` gibi |
  | `takip govde` | `go-after govde` | `govde`'nin aynı anda başlayan yürüyüşünün izinden, arkasında kalarak yürür | öbürünün yürüyüşü kadar |
  | `ver kova govde2` | `give kova govde2` | elindekini `govde2`'ye uzatır, o da elinden alır | 1.6 s |
  | `tımar at` | `groom at` | atın böğrünü eliyle ileri geri fırçalar | 3 s, uzun süre verilince sürer |
  | `yemle at` | `feed at` | avucunu atın ağzının altına uzatır | 2.4 s, uzun süre verilince tutar |
  | `yedek at` | `lead at` | atı yularından, başının yanından tutar; yürürken de bırakmaz | 2 s, uzun süre verilince tutar |
  | `bin tekne` | `get-on tekne` | iskeleden teknenin kenarını aşıp içine adım atar, oturur | 2.4 s |
  | `kürek kurek 3` | `paddle kurek 3` | oturduğu yerde küreği iki eline alır, sağdan soldan üç kez çeker | 2.2 s, sonraki her çekiş 1.7 s |
  | `bin motor` | `get-on motor` | bacağını aşırıp motosiklete biner, elleri gidonda | 2.4 s |
  | `topalla` | `limp` | sağ bacağı yaralı yürür, eli uyluğunda; `sol` öbür bacak; `karın`, `kol` başka yara | adımı 1.25 s, döngü |
  | `yaralı` | `wounded` | iki büklüm durur, karnını tutar; `bacak`, `kol` başka yara | 2.4 s, döngü |
  | `sar` | `bandage` | kolunu sarar; `karın`; `bacak` diz çökerek | 3.2 s, 3.6 s |
  | `sendele` | `stagger` | dengesini kaybedip geri geri adımlar | adım adım |
  | `sıyrıl` | `evade` | geriye yaslanıp vuruştan kaçar | 0.8 s |
  | `fırlat top (4,0,0)` | `throw top (4,0,0)` | elindekini fırlatır, nesne oraya düşer | 0.9 s + uçuş |
  | `fırlat top govde2` | `throw top govde2` | elindekini `govde2`'ye atar, o havada yakalar | 0.9 s + uçuş |
  | `tekme top govde2` | `kick top govde2` | yerdeki topu ayağıyla `govde2`'ye yuvarlar, o ayağıyla durdurur | 0.8 s |
  | `it` | `push` | ağır bir şeye yaslanıp ite ite yürür | adımı 1.1 s, döngü |
  | `çek` | `pull` | ağır bir şeyi geri geri çeker | adımı 1.2 s, döngü |
  | `sinsi` | `sneak` | eğilip sessizce yürür | adımı 1.4 s, döngü |
  | `nişan-al` | `take-aim` | iki eliyle silahı öne doğrultur, indirir | 1.5 s |
  | `ateş` | `shoot` | nişan alıp ateş eder, silah geri teper; `ateş 4` art arda dört kez | 0.9 s, sonraki her atış 0.27 s |
  | `gerile` | `back-up` | önüne bakarak geri geri yürür | adımı 0.9 s, döngü |
  | `dön 180`, `dön sağ 90`, `dön geri` | `turn-round 180`, `turn-round right 90` | olduğu yerde adım adım döner; sayı yazılmazsa 90 derece, yön yazılmazsa sola | adımı 1.1 s |
  | `yanla` | `strafe` | önüne bakarak sağa yan yürür; `sol` ile sola | adımı 0.8 s, döngü |
  | `tırman` | `climb` | el el, ayak ayak merdivene tırmanır | adımı 1.1 s, döngü |
  | `yüz` | `swim` | kurbağalama yüzer | kulacı 1.6 s, döngü |
  | `kulaç` | `freestyle` | serbest stil yüzer: kollar sırayla, gövde yana döner, ayaklar çırpar | kulacı 1.6 s, döngü |
  | `su-bekle` | `tread` | suda dik durur, kollar ve ayaklar yavaşça çalışır, baş sudan çıkar | 1.6 s, döngü |
  | `su-altı` | `underwater` | su altında yüzer: iki kolu bacaklarına kadar çeker, süzülür, bacakla vurur | kulacı 2 s, döngü |
  | `kenara-tutun` | `hold-edge` | suda kenara tutunur, kolları kenarın üstünde, bacakları sarkık | 2.4 s, döngü |
  | `boğul` | `drown` | yüzemez: batıp çıkar, başı geride, kollarıyla suya çarpar | 1.2 s, döngü |
  | `kurtar eda 2` | `rescue eda 2` | boğulanı koltuk altlarından tutup sırtüstü 2 m çeker, sonra bırakır | 2.1 s + yol |
  | `dal (2,0,-1.15)` | `dive (2,0,-1.15)` | kenardan çömelip kendini atar, kavis çizip suya düz girer | 1.5 s |

  `gerile`, `yanla`, `it`, `çek`, `sinsi`, `tırman` ve `yüz` tek başına yazılınca yerinde döner; karakteri oyun motoru taşıyacaksa böyle kullan. Sayı verilince o kadar yol alır ve süresi kendiliğinden çıkar: `gerile 2`, `yanla 1.5, sol`, `tırman 3`. Yol alanlardan `yüz` dışındakiler ayakta başlar, ayakta biter. `yüz` hep yatay kalır. `tırman` zemini aramaz: tırmanılacak yükseklik kadar sayı ver, sonra `yürü ..., devam` ile üstte yürüt.

  Yüzme: `dal (2,0,-1.15)` iki metre öteye ve kalça su yüzüne inecek kadar aşağı atlar (bacak boyu 0.9 olan figürde -1.15, su yüzü kenardan 0.3 aşağıda). Dalış suda biter; arkasından `yüz`, `kulaç` ya da `su-bekle` yaz, sonuna `devam` ekle. Sudan çıkmak için `çık kenar, devam`: kenara tutunup çıkar, ayakta kalır.

  ```text
  klip yüzme
  govde: dal (2,0,-1.15), 0..1.5
  govde: kulaç 2.1, 1.5..3.6, devam
  govde: çık kenar2, 3.8..6.4, devam
  ```

  `su-altı` suyun yaklaşık yarım metre altından gider; arkasından `kulaç ..., devam` yazınca yüzeye çıkar. `kenara-tutun` için önce kenara kadar yüz; ardından `çık kenar, devam` ile çıkar.

  Kurtarma: boğulan (`eda: boğul`) kurtarıcıya sırtını dönük dursun, kurtarıcı başının arkasına gelsin; uzaksa program ne kadar yaklaşacağını söyler. `kurtar eda 1` boğulanı tutar, sırtüstü yatırır, kurtarıcı geri geri yüzerek onu 1 m çeker ve bırakır. Boğulanın `boğul` satırına bitiş yazmana gerek yok: kurtarıcı tuttuğu anda çırpınma biter. Öbürü önceden `boğul` yapmıyorsa program uyarır. Örnek: `examples/kurtarma.kimilti`.

  `yuvarlan` tek başına yazılınca karakteri öne taşır; oyunda klip bitince karakter eski yerine döner. Karakteri oyun motoru taşıyacaksa `yuvarlan, yerinde` yaz: takla olduğu yerde atılır, klip süresince karakteri bacak boyunun yaklaşık 2,2 katı kadar ilerletmek oyunun işidir. `atla` mesafe yazılmazsa zaten yerindedir.

  Oturma: `yükseklik=` kalçanın yerden kaç metre yukarıda duracağıdır (yazılmazsa 0.45). Ayaklar yerinde kalır, figür arkasındaki yere oturur. Klipler birbirine tam bağlanır: `bekle` → `otur` → `otur, döngü` → `kalk` → `bekle`. Hepsine aynı yüksekliği yaz:

  ```text
  klip otur
  govde: otur, yükseklik=0.45
  klip oturmuş, döngü
  govde: otur, yükseklik=0.45, döngü
  klip kalk
  govde: kalk, yükseklik=0.45
  ```

  `otur, 0..10` aynı hızla oturur, on saniye dolana kadar oturur hâlde bekler. Düşüp kalkma: `adam: öl, 0..1.4` ve ardından `adam: doğrul, 1.4..3.4, devam`; `öl, sol` ardından `doğrul, sol` gelir. (`öl`'ün hemen ardından yazılan `kalk` da `doğrul` sayılır. Kendi klibinde tek başına yazılan `kalk` ise oturduğu yerden kalkmaktır.)

  Eşya tutma: figür nesnenin tam önünde dursun (insan boyunda yaklaşık yarım metre); uzaksa program uyarır. `tut` ile `bırak` ya da `fırlat` arasında figür yürür, oturur, savurur; nesne elinde kalır.

  ```text
  govde: tut kutu, 0..1.5
  govde: yürü (2,0,0), 1.5..3.5, devam
  govde: bırak kutu, 3.5..5, devam, yükseklik=0.4
  ```

  Büyük nesneyi iki eliyle, küçük ya da uzun olanı (top, kılıç) tek eliyle tutar; `tek-el`, `iki-el` ve `sol` bunu değiştirir. Tek elde tutulan şey elle birlikte hareket eder: kılıcı `tut`, sonra `savur`. Uzun nesneyi kendine yakın ucundan tutar; başka yerinden tutsun istersen `kabza=(x,y,z)` ile nesnenin sahnedeki o noktasını yaz. `yükseklik=` nesnenin konacağı masanın yüksekliğidir. Oyun için elinde eşyayla dönen klip: `govde: tut kutu, elde` (baştan elindedir) ve altına `govde: yürü`. Kendi klibinde tek başına yazılan `bırak kutu` da nesneyi baştan elinde sayar. Örnek: `examples/tasima.kimilti`, `examples/tasima.gif`.

  Kapı, sandık, kol: `aç` ile `kapat` hem figürü hem nesneyi oynatır; el kolu tutar, nesne menteşesinden döner. Ne olduğunu biçiminden anlar:

  - İnce ve dik duran **kapıdır**: figürden öteye açılır (90°), menteşesi figürün solundadır. `menteşe=sağ` ya da `sol` (sol elle açar) öbür yana alır.
  - İnce uzun çubuk **koldur**: dibinden, figüre doğru döner (60°).
  - Geri kalanı **kapaktır**: figüre yakın kenarı yukarı kalkar (100°). Sandığın gövdesi ile kapağı ayrı nesneler olsun, `aç kapak` yaz.

  Açıyı sayıyla değiştirirsin: `aç kapi 70`. Kol uzanamaz olunca el bırakır, nesne gerisini kendi tamamlar. Kapı tokmağını `bağla tokmak -> kapi` ile bağla ki birlikte dönsün. Figür kapının yaklaşık 45 cm önünde dursun. Açıp içinden geçmek ve arkasından kapatmak:

  ```text
  govde: aç kapi, 0..1.6
  govde: yürü yol (0,0,0) (0.5,-0.05,0) (1.5,-0.15,0) (1.9,0.1,0) (1.6,0.35,0) (1.5,0.35,0), 1.6..5, devam
  govde: kapat kapi, 5..6.6, devam
  ```

  Kendi klibinde tek başına yazılan `kapat kapak` nesneyi açık sayarak başlar. Kapı bir adımdan uzaktaysa önce yanına yürüt, yoksa program uyarır. Örnek: `examples/kapi.kimilti`, `examples/kapi.gif`.

  Kapıyı kendine çekmek: `aç kapi, çekerek` (2.4 s). Figür kapının önünde nerede durursa dursun, kapı geçerken kenara bir adım atar, sonra yerine döner. Böyle açılmış kapıyı kendi klibinde kapatmak: `kapat kapi, iterek`. Kapatırken açık kapıya bir adım yaklaşır, kapıyla birlikte yerine döner; adım atmaya vakit kalsın diye `kapat kapi`ye de 2.4 saniye ver (`0..2.4`). Bir kolu öteye itmek de `aç salter, iterek`.

  Çekmece: adında `cekmece` (ya da `drawer`) geçen nesne döner değil, figüre doğru kayar: `aç cekmece`, `aç cekmece 0.3` (metre), `kapat cekmece`. Başka adlı nesne için `aç alt_goz, çekmece` yaz. Figür yaklaşık 65 cm önünde dursun ki çekmeceye yer kalsın.

  Duvar: `aş duvar` üstünden geçip arkasında, `çık duvar` üstüne çıkıp orada durur. Yükseklik, kalınlık ve uzaklık nesneden ölçülür; figür duvarın yaklaşık yarım bacak boyu (insanda 45 cm) önünde, ona dönük dursun. İnsan boyundaki bir figür en çok 1 m kadar bir duvarı aşar, 2.3 m kadar bir yere çıkar; olmuyorsa program nedenini söyler. Göğsünden yüksek bir duvarda sıçrayıp kenarına tutunur, asılır, kendini yukarı çeker; buna 2.6 saniye ver (`çık duvar, 0..2.6`). Ardından `devam` ile sürdür; aşağı atlamak için `atla`ya eksi yükseklik ver:

  ```text
  govde: çık kasa, 0..1.8
  govde: yürü (0.9,0,0), 1.8..3, devam
  govde: atla (0.9,0,-0.9), 3..4.1, devam
  ```

  Koşarken durmadan: `koş`un ardına `aş duvar, ..., devam` yaz ve duvara bir metre kadar kala başlat. Figür hızını kesmez, koştuğu hızla öbür yana iner; ardından yine `koş`. Daha yakından başlarsa durup aşar.

  ```text
  govde: koş (2.7,0,0), 0..0.7
  govde: aş duvar, 0.7..1.4, devam
  govde: koş (2.7,0,0), 1.4..2.1, devam
  govde: kay, 2.1..3.2, devam
  ```

  `kay` baktığı yöne bacak boyunun üç katı kadar kayar; mesafeyi `kay (3,0,0)` diye yazabilirsin.

  Örnek: `examples/duvar.kimilti`, `examples/duvar.gif`, `examples/parkur.kimilti`, `examples/parkur.gif`.

  Kenarda asılı: `asıl` ile tutunur, `asıl duvar, döngü` ile asılı bekler, `yanla duvar 2` ile sağa, `, sol` ile sola gider, `çık duvar` ile yukarı çıkar ya da `in duvar` ile iner. Art arda `devam` ile bağlanır:

  ```text
  govde: asıl duvar, 0..1.2
  govde: yanla duvar 1.2, 1.2..3.6, devam
  govde: çık duvar, 3.6..5.4, devam
  ```

  Her biri kendi klibinde tek başına da yazılır; o zaman figür baştan asılıdır (`çık` için `çık duvar, asılı` yaz). Duvar insan boyundaki bir figür için yaklaşık 1.5 ile 2.4 m arasında olmalı.

  Direk ya da ip: `tırman ip 2` iki metre tırmanır ve tutunarak kalır, `in ip, ..., devam` kayarak indirir. İnce uzun nesne figürün 30-35 cm önünde dursun. Mesafesiz `tırman ip` yerinde döner, oyun için hızı dosyaya yazılır.

  İki figür: tek satır ikisini de oynatır. Karşılıklı dursunlar; el sıkışmada aralarında 80 cm, kaldırmada 1 m kadar olsun.

  ```text
  govde: el-sık govde2
  govde2: öl, 0..1.4, yön=-x
  govde: kaldır govde2, 1.6..4
  ```

  `kaldır`dan önce öbürü yatıyorsa (`öl`) ya da oturuyorsa (`otur`) oradan kalkar. `sol` ile sol ellerini kullanırlar. Uzak ya da sırtı dönük dururlarsa program uyarır. Bir dosyada iki iskeletli karakter varsa her biri için bir satır yaz, dosyadaki sırayla: `figür adam: otomatik`, `figür eda: otomatik`.

  Örnek: `examples/asili.kimilti`, `examples/asili.gif`, `examples/ikili.kimilti`, `examples/ikili.gif`.

  Dövüş: vuruşun kime olduğunu yazınca yumruk ya da ayak ona değer, öbürü de tam o anda karşılık verir. Ne yapacağını sen de söyleyebilirsin:

  ```text
  govde: vur govde2, 0..0.6
  govde: vur govde2, sol, savun, 0.7..1.3
  govde: tekme govde2, öl, 1.5..2.3
  ```

  Karşılık yazmazsan `ittir` sendeletir, `yere-ser` düşürür, ötekiler sarsar. Yazabileceklerin: `sarsıl`, `sendele`, `öl`, `savun` (bloklar), `sıyrıl` (geri kaçar), `çömel` (altından kaçar), `ıska` (hiçbir şey yapmaz). Vuruşun nereye değdiğini de ekleyebilirsin: `vur govde2, kafa`, `vur govde2, öl, arkadan` (ekler aşağıda, "Vurulma ve ölme"). Aralarında 90-100 cm olsun; uzaksa program ne kadar yaklaşması gerektiğini söyler. `ittir` öbürünü geriye götürür, sonraki vuruştan önce yaklaş. Yere düşen önce kalkmalı: `doğrul` ya da `kaldır govde2`. Dört ayaklılar da saldırır: `kurt: saldır govde2`.

  Oyun için: her vuruşun değdiği an dosyaya yazılır (`extras.kimilti.hits`: `time`, `by`, `on`, `move`, `answer`). Can azaltma, ses ve kıvılcım o ana bağlanabilir. Kaçılan vuruş listede olmaz.

  Örnek: `examples/dovus.kimilti`, `examples/dovus.gif`.

  Silahlar: elde kılıç varsa `savur` ve `sapla` kılıcı hedefe değdirir. Öbürü `savun` ise kılıç kalkanda ya da öbür kılıçta durur; `çömel` ise üstünden geçer. `savun` eldekine bakar: kalkan varsa arkasına saklanır, kılıç varsa onu kaldırır, boş elle kollarıyla korunur.

  ```text
  govde: tut kilic, elde
  govde2: tut kalkan, kalkan, elde
  govde: savur govde2, savun, 0.2..1.2
  ```

  `tut kalkan, kalkan` kalkanı sol kola takar. `tut yay, yay` yayı sol ele verir. `tut mesale, dik` ise kol ne yaparsa yapsın nesneyi dik tutar (meşale, bayrak). Aralık: 80 cm'lik kılıçla `savur` için 130-160 cm, `sapla` için 160-170 cm. Saplamaya yer yoksa program söyler.

  Ok ve yay: oku figürün sırtında, kuyruğu omuz hizasında ve yukarıda olacak biçimde modelle. Kiriş iki yarım ince parça olsun; gerilince ele kadar gelir, bırakınca düzelir.

  ```text
  govde: tut yay, yay, kiriş=ip_ust ip_alt, elde
  govde: ok-at ok govde2, savun
  ```

  Ok bir figüre (`ok-at ok eda`) ya da bir noktaya (`ok-at ok (8,0,1)`) gider, değdiği yere saplanıp onunla birlikte hareket eder. Kalkana da saplanır; kaçılırsa geçip yere düşer. Her atış için ayrı ok gerekir. Havada hep 0.3 saniye kalır.

  Örnek: `examples/kilic.kimilti`, `examples/kilic.gif`, `examples/okcu.kimilti`, `examples/okcu.gif`.

  At üstünde: binici at nereye giderse onunla gider, dörtnalda öne eğilir. Atın hareketini kendi satırına, binicininkini kendi satırına yaz:

  ```text
  at: koş (9,0,0), 0..2
  govde: bin at, üstünde
  govde: tut kilic, elde
  govde: savur govde2, 0.5..1.4
  ```

  `bin at, üstünde` klibe atın üstünde başlar; `üstünde` yazmazsan figür yanından biner. Binmek için atın sırtının ortasında, yanında dursun (gövdesine 15-90 cm); uzaksa program ne kadar olduğunu söyler. Binip inerken at dursun (`at: bekle`). Eyer üstünde `savur`, `sapla`, `ok-at`, `vur`, `savun` ve öbür üst gövde hareketleri çalışır; gövdesini hedefe döndürür. `öl` attan düşürür, ardından `doğrul, ..., devam` yazılabilir. `in at, ..., devam` sonrasında yürüyüp gidebilir.

  Örnek: `examples/binici.kimilti`, `examples/binici.gif`.

  Araba ve motosiklet: aynı `bin` ve `in` dört ayaklı olmayan bir nesneyle de çalışır. Figür kapının yanında, arabaya bakarak ya da yan dönerek dursun; arkasını koltuğa döner, başını eğer, bacaklarını içeri alır. Araba gittiği yere sürücüyü ve yolcuyu da götürür:

  ```text
  araba: yol (0,0,0) (3,0,0) (6,2.5,0), 0..6, dön
  govde: bin araba, içinde
  govde2: bin araba, içinde, koltuk=yolcu
  govde2: ateş 3, 1..3, camdan
  ```

  `içinde` (`inside`) klibe koltukta başlatır; süre yazılmazsa figür bir sonraki hareketine kadar oturur. Koltuk `koltuk=sürücü`, `yolcu`, `arka-sol`, `arka-sağ` (`seat=driver, passenger, back-left, back-right`); yazılmazsa sürücü. Koltuk arabanın önüne göre bulunur: arabanın önü `+x` olsun, sürücü solda. Figür kendi tarafındaki kapıdan biner; öbür taraftaysa program söyler. Sürücü direksiyonu tutar, araba döndükçe direksiyon da elleriyle birlikte döner. Direksiyon arabanın `direksiyon` (ya da `steering`, `wheel`) adlı parçasıdır; başka adı varsa `direksiyon=simit` yaz. `ateş ..., camdan` (`out-window`) oturan figürü kendi tarafındaki cama döndürüp ateş ettirir; arka koltuktan da olur. Sürücü ateş ederken iç eli direksiyonda kalır ve araba döndükçe direksiyonu çevirmeye devam eder; dış eliyle camdan ateş eder, gövdesini de yalnız o kadar döndürür. Araba içinde `öl` figürü koltuğunda öne (`soldan`/`sağdan` ile kapısına doğru yana) yığar, eller direksiyondan düşer, araba nereye giderse onu da götürür. `öl, dışarı` (`die, fall-out`) kendi kapısından yere düşürür. Yolcu `in araba` ile kendi tarafından iner. `sarsıl` koltukta da, binerken de oynar. Araba siper de olur: figür yanına, ona bakarak gelsin, `siper araba`. Motosiklette `öl` attan düşer gibi yana düşürür. Oturan figür `tut canta` ile arkaya ya da yana dönüp eşyayı alır, `bırak canta` ile yanındaki koltuğa koyar (kol boyu kadar uzakta olsun). `ittir govde2, dışarı` (`shove ..., out-of-car`) yanındakini kendi kapısından iter; o yere düşer, `doğrul, ..., devam` ile kalkar. Yan koltuktaki (örneğin sürücü vurulunca) `direksiyonu-kap` (`grab-wheel`) ile ortaya kayar, sürücüye doğru eğilip iç eliyle direksiyonu tutar; araba döndükçe direksiyonu o çevirir ve bir sonraki hareketine kadar öyle kalır. Yalnız sürücünün yanındaki koltuktan olur; sürücü yaşıyorsa ikisi birden direksiyonda olur. Oturan figür `içeri-çek govde, koltuk=arka-sol` (`pull-in ..., seat=back-left`) ile kapının yanındakine uzanıp onu tutar; o da aynı anda o koltuğa biner (kapının yanında, arabaya bakarak dursun). Oturduğu araçtan yanındaki öbür araca ya da motora inmeden geçmek için `bin araba2, atla` (`get-on ..., leap`); `koltuk=` ile hangi koltuğa düşeceği söylenir. Figür çömelip sıçrar, boşluğun üstünden geçer ve koltuğa ya da sele oturur; iki araç yan yana giderken de olur. Öbür araç en çok 2 metre kadar yanda olsun. Bir araçtan inip ötekine binmek için `in araba` ardından `bin motor, ..., devam`; figür motorun yanına inmiş olsun. Arabanın genişliği bacak boyundan darsa motosiklet sayılır: ata biner gibi bacağını aşırır, gidona uzanır, öne eğilir. Örnek: `examples/araba.kimilti`, `examples/araba.gif`, `examples/pusu.kimilti`, `examples/pusu.gif`, `examples/yolculuk.kimilti`, `examples/yolculuk.gif`, `examples/kacis.kimilti`, `examples/kacis.gif`, `examples/atlama.kimilti`, `examples/atlama.gif`, `examples/surus.kimilti`, `examples/surus.gif`.

  At arabası: `koşum araba -> at_govde` (`hitch`) arabayı, atın (ya da başka bir hayvanın) arkasına bağlar. Arabayı sahnede atın arkasına, önü ata bakacak şekilde koy; önü atın arkasında tutulur, araba tekerleklerinin üstünde arkasından gelir ve dönemeçte römork gibi döner. Arabanın adı `teker`, `tekerlek`, `tekerler`, `tekerlekler`, `wheel` ya da `wheels` olan (arkasından sayı ya da `_` gelebilir: `teker_sol`) parçaları (`bağla tekerler -> araba`) gittikçe kendi ortalarından döner. Koşumlu araba kapısız sayılır: her yanından binilir, ön koltuktaki arabacı dizginleri tutar (elleri önde, dizlerinin üstünde). `in araba` bindiği yere iner; `içinde` ile binmişse kendi koltuğunun yanına iner. Teknedeki gibi `öl, dışarı` bindiği yanın öbür tarafına düşürür. Atı her zamanki gibi yürüt, koştur: `at_govde: koş yol (0,0,0) (5,0,0) (8,3,0), 0..3.4`. Arabayı iki (ya da daha çok) hayvan yan yana çekebilir: `koşum araba -> at_govde at2_govde`; arabanın önü aralarındaki noktaya bağlanır, ikisini de aynı yöne yürüt. Arabacı `dizgin-salla` (`shake-reins`) ile yola çıkar, `dizgin-çek` (`pull-reins`) ile durur; atların ne zaman yürüyüp duracağını sen yazarsın (dizgin bittikten hemen sonra yürüt, çekmeye başladıktan sonra yavaşlatıp durdur). Örnek: `examples/atarabasi.kimilti`, `examples/atarabasi.gif`, `examples/arabaci.kimilti`, `examples/arabaci.gif`.

  Çiftlik işleri: `odun-kes`, `kaz`, `tırmıkla` (`chop`, `dig`, `rake`) aleti iki eline alır; alet yerde, dayalı ya da elinde (`tut balta`) olabilir. Hareket başlarken iki eline gelir, bitince yerine (ya da tutan eline) döner. Aletin uzun yanı sapıdır; geniş ucu başı sayılır (baltanın demiri, küreğin ağzı, tırmığın dişleri). Balta için sol el sapın ucunda, sağ el yukarıda; kürek ve tırmık için sağ el sapın tepesinde, sol el aşağıda. Kürek toprağa en çok 14 cm girer; balta ve tırmık yerin altına inmez. Önündeki kütüğe vurması için kütüğü figürün yarım metre kadar önüne koy. `tut kova, sapından` (`by-handle`) kovayı, feneri tek elle tepesinden tutar; yürürken kol sallansa da dik durur. Örnek: `examples/ciftlik.kimilti`, `examples/ciftlik.gif`.

  Yük taşıma: `tut cuval, omzunda` (`on-shoulder`) yerdeki çuvalı, odunu tek elle alıp sağ omzuna, uzun yanı önden arkaya gelecek biçimde koyar; eli önünde, üstünde durur (`sol` ile sol omza). Yürür, koşar, `bırak cuval` ile önüne indirir. `dök kova` (`pour`) için kova önce `tut kova, sapından` ile elde olsun; figür kovayı önüne kaldırır, öbür eliyle dibinden tutar, ağzını öne doğru devirir ve geri sarkıtır. Kova sapından tutulmuyorsa program uyarır. `bırak odun, üstüne=kutuk` (`onto=`) odunu kütüğün tam ortasına, alt yüzü kütüğün üstüne değecek biçimde koyar; kütük daha önce taşınıp konmuşsa da olduğu yere bakar, böylece odunları üst üste yığarsın: `bırak odun1, üstüne=odun2`. Figür kütüğün yarım metre kadar önünde dursun. Bir hareket bitmeden sonrakini başlatırsan (örneğin `tut` sürerken `yürü`) program yine uyarır, ama ilk hareket artık birden kesilmez, 0.3 saniyede ötekine geçer. Örnek: `examples/yuk.kimilti`, `examples/yuk.gif`.

  El arabası: `tut elarabasi, kollarından` (`by-handles`) arabayı arkasındaki iki kolundan tutar. Kolları nesnenin arkaya en çok çıkan iki ucudur (biri solda, biri sağda); tekerlek önde, yere değen yerdir. Figür eğilip kolları kavrar, kalkarken arabanın arkası el hizasına kalkar, ön tekerlek yerde kalır; araba kollar ele gelecek kadar tekerleği üstünde geri ya da ileri gider. Sonra figür nereye yürürse araba önünde gider. Adı `teker` (`tekerlek`, `wheel`) olan parçayı `bağla teker -> elarabasi` ile bağla ki gittikçe dönsün; içindeki yükü de `bağla tas -> elarabasi` ile bağla. `bırak elarabasi` arabayı olduğu yere indirir. Figür arabanın arkasında, kolların hemen arkasında dursun. Örnek: `examples/elarabasi.kimilti`, `examples/elarabasi.gif`. Yokuşta da olur: figürün `yürü yol` satırındaki yükseklikler zemindir; araba figürün bastığı yerle birlikte kalkar ve tekerlek önündeki zemine basacak kadar kollarının çevresinde eğilir, yokuş yukarı burnu kalkık, aşağı burnu düşük. Örnek: `examples/yokus.kimilti`, `examples/yokus.gif`.

  Birlikte taşıma: `tut sedye, birlikte` (`together`) iki figürün ikisine de yazılır; her biri sedyenin bir ucunda, aynı yöne bakarak dursun, sedyenin sopaları iki yanlarında kalsın. İkisi de eğilir, sopaları tutar; sedye ellerinin arasında, düz kalkar ve uzun yanı birinden ötekine gelecek biçimde ikisiyle birlikte gider. İkisine aynı `yürü` satırını yaz. `bırak sedye` ikisine de yazılır, sedye olduğu yere düz iner. Yalnız biri `birlikte` derse program uyarır ve sedye yerinden kalkmaz. Köşeli yolda öndekine yolu yaz, arkadakine `takip`: `govde: yürü yol (0,0,0) (1.5,0,0) (3,2,0), 1.4..6, devam` ve `govde2: takip govde, 1.4..6, devam`. Arkadaki öndekinin geçtiği yerlerden, aynı hızla ve aynı uzaklıkta arkasında gelir; köşede sedyeyle birlikte döner. İki satırın zamanı aynı olsun; değilse program söyler. `takip` sedyesiz de olur: biri ötekinin peşinden yürür. Örnek: `examples/sedye.kimilti`, `examples/sedye.gif`.

  Elden ele verme: `ver kova govde2` (`give`) elindekini öbür figüre verir. İkisi yüz yüze, aşağı yukarı bir kol boyu aralıkla dursun. Veren eşyayı ikisinin ortasına, kolunun uzandığı yüksekliğe uzatır; alan aynı anda elini uzatır ve veren bıraktığı anda tutar. Tek elle tutulan (kova, `sapından`) tek elle, iki elle tutulan (kutu) iki elle alınır; alan, verenin ellerine değmesin diye eşyayı kendine yakın yarısından tutar. Sonra eşya alanda kalır, `bırak kova` ile indirir ya da `ver` ile başkasına verir. İkisi çok uzaksa program uyarır. Örnek: `examples/ver.kimilti`, `examples/ver.gif`.

  Fırlatıp yakalama: `fırlat top govde2` topu öbür figüre atar. Top yakalayanın göğsünün önüne, atanın tarafına doğru uçar; yakalayan elini o yere uzatır ve top geldiği anda tutar. Küçük şeyi tek elle, büyüğünü iki elle yakalar. Yakalayan için ayrı satır yazılmaz. Yakaladıktan sonra `fırlat top govde` ile geri atabilir, `bırak top` ile indirebilir. İki figür yüz yüze dursun. Örnek: `examples/yakala.kimilti`, `examples/yakala.gif`.

  Ayakla pas: `tekme top govde2` yerdeki topa sağ ayakla vurur; top yerde yuvarlanarak, giderek yavaşlayıp öbür figürün sağ ayağının önünde durur, o da ayağını üstüne koyar. Durduran için ayrı satır yazılmaz. Top vuranın sağ ayağının hemen önünde dursun; uzaktaysa ya da birinin elindeyse program söyler. Durduran topu `tekme top govde` ile geri verebilir. Başka bir figüre `tekme govde2` yazmak eskisi gibi vuruştur. Örnek: `examples/pas.kimilti`, `examples/pas.gif`.

  Merdivende yük: elde, omuzda ya da kucakta taşınan şey `yürü yol ..., basamak=0.18` ile merdivenden figürle birlikte çıkar; üst sahanlıkta `bırak` onu sahanlığın üstüne koyar. Sedye taşıyanların bastığı yerin yüksekliğine göre kalkar: öndeki merdivende yükseldikçe sedye o yana eğilir, ikisi de çıkınca yine düzleşir; bırakılınca bastıkları basamağın üstüne iner. Öndekine merdivenli yolu yaz, arkadakine `takip`. Örnek: `examples/merdiven_yuk.kimilti`, `examples/merdiven_yuk.gif`.

  At bakımı: `tımar`, `yemle`, `yedek` (`groom`, `feed`, `lead`) bir hayvanla yapılır; hayvan o klipte bir şey yapıyor olsun (en azından `bekle`). Figür `tımar` için atın yanında, böğrüne bakarak dursun: yakın eli, önündeki yerde böğrü ileri geri fırçalar. `yemle` için atın başının önüne ya da yanına yürüt: eli ağzının altına gider. Bu ikisinde figür, klipteki ilk hareketiyse kendiliğinden ata döner; önce yürüyorsa yolu ata bakarak bitsin. `yedek at, 1..6` atı başının yanından tutar; o sürede ikisini birlikte `yürü` (aynı yol, aynı süre): el, at nereye giderse yularda kalır. Örnek: `examples/bakim.kimilti`, `examples/bakim.gif`.

  Kızak: `koşum kizak -> k_govde k2_govde` ile kurtlar (ya da köpekler, atlar) kızağı çeker; kızak dar olsa da motosiklet sayılmaz. Sürücü `bin kizak, koltuk=ayakta` (`seat=standing`) ile arkadaki kızak ayaklarının üstüne adım atar, ayakta durur ve önündeki tutamağı tutar. Bunun için kızağın arka ucu tutamağın arkasında kalsın (sürücü kızağın uzunluğunun yarısından biraz fazla geride durur). Yolcu önde `koltuk=sürücü` ile oturur. Giden kızaktan `in kizak` ile inen figür kızakla birlikte gider, inince indiği yerde kalır; kızak yoluna devam eder. Bu, ata, arabaya ve tekneye de geçerli: inen figür artık hayvanın soluğuyla inip kalkmaz. Örnek: `examples/kizak.kimilti`, `examples/kizak.gif`.

  Tekne: adı `tekne`, `kayık` (`kayik`), `sandal`, `kano`, `bot`, `boat` ya da `canoe` olan araç tekne sayılır; arkasından sayı ya da `_`, `-` gelebilir (`tekne2`, `kayik_mavi`), ama `sandalye` tekne değildir; kapısı, direksiyonu yoktur, her yanından binilir. Figür iskelede, oturacağı yerin yanında, teknenin önüne bakarak dursun; iskele oturağın üstünde ya da aynı hizadaysa figür kenarı aşıp teknenin tabanına adım atar, sonra oturur. `in tekne` onu bindiği yere geri çıkarır. `kürek kurek 3` (`paddle kurek 3`) oturan figüre küreği iki eliyle aldırır ve ucunu sırayla sağdan ve soldan suya daldırarak üç kez çektirir; bitince kürek yine teknenin içine bırakılır. Küreği teknenin içine koy ve `bağla kurek -> tekne` yaz; adı `kurek`, `kürek`, `paddle` ya da `oar` olan (arkasından sayı gelebilir) parça teknenin biçiminden sayılmaz. Küreksiz `kürek 3` yalnız kolları oynatır. Tekneyi `taşı` ya da `yol` ile sen götürürsün. Teknede `öl, dışarı` figürü bindiği taraftan öbür yana, suya düşürür. `içeri-çek govde2, koltuk=arka-sol` sudakini (`su-bekle`) teknenin yanından içeri alır. Örnek: `examples/tekne.kimilti`, `examples/tekne.gif`.

  `nişan-al`, `ateş`, `kucakla`, `iç`, `otur`, `savun` ve `çömel` daha uzun bir aralık alınca ağır çekime girmez, duruşu o kadar uzun tutar: `nişan-al, 0..5`. `ateş, 0..3` üç saniye boyunca nişan alıp sonunda ateş eder.

  Üst üste bindirme: `vur`, `savur`, `savun`, `sarsıl`, `selamla`, `kullan`, `fırlat`, `iç`, `kutla`, `kucakla`, `nişan-al` ve `ateş`, aynı figürün `yürü`, `koş`, `atla`, `bekle`, `otur` gibi bir hareketi ya da adım adım giden hareketleri (`gerile`, `sinsi`...) sürerken başlarsa onun üstüne oynar. Kollar, kafa ve gövde hareketi yapar, bacaklar kendi işine aynen devam eder:

  ```text
  govde: koş (6,0,0), 0..2
  govde: savur, 0.6..1.4
  ```

  `tekme`, `çömel`, `yuvarlan`, `al` ve `öl` bacakları da kullandığı için bindirilemez; program uyarır ve sonraki hareket öncekinin yerini alır.

  `sol` öteki eli ya da ayağı kullandırır, `0..0.4` gibi bir aralık hareketi hızlandırır ya da yavaşlatır, `tekrar` yineler, `devam` bir önceki hareketin bıraktığı yerden ve yönden sürdürür. Yere basan ayak kaymaz. `öl`, `doğrul`, `otur` ve `kalk` dışındaki hareketler ayakta başlar ve ayakta biter, bu yüzden klipler birbirine eklenir. `figür` satırı `yürü` ve `koş` için de geçerlidir. Çömelme ve atlama için iki parçalı bacak (`dizler=`) gerekir. Örnek: `examples/karakter.kimilti`, `examples/karakter.glb` (18 klip), `examples/karakter.gif`. Nişan, geri ve yan yürüme, tırmanma, yüzme: `examples/macera.kimilti`, `examples/macera.gif`, `examples/macera_tirman.gif`. Oturma, taşıma, itme, düşüp kalkma: `examples/gunluk.kimilti`, `examples/gunluk.gif`.
- Hazır karakterler (tek parça, içi iskeletli; Mixamo ve benzerleri): tek satır yeter.

  ```text
  figür adam: otomatik
  klip yürü
  adam: yürü
  klip vur
  adam: vur
  ```

  kımıltı kemikleri adlarından bulur (`LeftUpLeg`, `thigh.L`, `calf_l`, `sol_ust_bacak` gibi) ve bütün karakter hareketleri çalışır; dört ayak üstünde duran iskeletlerde dört ayaklı hareketler. Model hangi duruşta yapılmış olursa olsun (kollar iki yana açık da olsa) kollar yana iner, yüzü baktığı yöne gider, basan ayak düz durur ve kaymaz. Dosyaya yalnızca kemiklerin dönüşü yazılır, modelin kendisi ve varsa eski animasyonları değişmez.

  `kimilti nodes model.glb` iskeletin tanınıp tanınmadığını söyler. Adlardan anlaşılmıyorsa parçalı figürdeki gibi kendin yazarsın: `figür kalca: bacaklar=.. .., dizler=.. .., kollar=.. .., dirsekler=.. .., kafa=..`. İçinde iki nokta olan adlar tırnağa alınır: `"mixamorig:Head": döndür y 20`. Elle `kemik` ve `deri` ile kurulan iskeletlerde de çalışır. Örnek: `examples/iskelet.kimilti`, `examples/iskelet.gif`.
- Başka modelin animasyonunu oynatma: elindeki bir `.fbx` ya da `.glb` dosyasındaki animasyonu (Mixamo'dan bir dans, başka bir karakterin koşusu) senin figürün oynar. Kemik adları, boyları ve duruşları ayrı olabilir.

  ```text
  figür adam: otomatik

  klip dans
  adam: oyna "dans.fbx"

  klip koş, döngü
  adam: oyna "asker.glb" "Run", yerinde
  ```

  Dosya, hareket dosyasının yanında aranır. İçinde birden çok animasyon varsa adını yaz; `kimilti nodes dans.fbx` adlarını ve sürelerini gösterir. Seçenekler:

  | Türkçe | English | Ne yapar |
  | --- | --- | --- |
  | `kes=1..4` | `cut=1..4` | animasyonun yalnız bu saniyelerini oynatır |
  | `hız=1.2` | `speed=1.2` | daha hızlı ya da yavaş |
  | `yerinde` | `in-place` | yol almaz; karakteri oyun motoru taşıyacaksa. Hızı `extras.kimilti.speed` alanına yazılır |
  | `tekrar=3` | `repeat=3` | art arda; yol alan animasyon kaldığı yerden sürer |
  | `0..2` | `0..2` | animasyonu bu aralığa sığdırır |

  Gövde bacak boyu kadar yol alır, ayaklar kaynaktaki gibi yere basar ve ek olarak kaymaz. İki modelde de parmak kemiği varsa parmaklar da oynar. Yüz, el ve `sarkan` satırları aynı klibe eklenebilir; figürün öteki hareketlerini ayrı klibe yaz. Parçalı figürlerde de çalışır. `klip ..., döngü` içinde başı ile sonu tutmayan animasyonun son anları başına bağlanır.

  Mixamo'dan indirdiğin `.fbx` doğrudan çalışır: animasyonu seç, Download'a bas, biçim FBX; "Without Skin" yeter, dosya küçük olur (Mixamo'nunkiler insan içindir). Model de `.fbx` olabilir (aşağıya bak). 2011'den eski (7.1 öncesi) `.fbx` okunmaz. Animasyonun kullanım hakkına dikkat et: başkasının animasyonu taşınınca senin olmaz. Örnek: `examples/aktar.kimilti`, `examples/aktar.gif`.

  Dört ayaklılarda da aynı satır çalışır; animasyon da dört ayaklı bir hayvanın olmalı (insanınkini hayvan, hayvanınkini insan oynayamaz):

  ```text
  figür at: otomatik

  klip koş, döngü
  at: oyna "geyik.glb" "Gallop", yerinde

  klip ulu
  at: oyna "kurt.glb" "ulu"
  ```

  Bacaktaki kemik sayısı, boyun ve gövde boyu ayrı olabilir: bacaklar katlandıkları yere göre eşleşir, kuyruk ve çene de oynar. Otlarken burun yere iner, yan yatan hayvan zemine gömülmez. Parçalı hayvanlar hem oynar hem verir: `examples/kurt.glb` içindeki 11 klip kendi hayvanına hazırdır. Örnek: `examples/suru.kimilti`, `examples/suru.gif`.
- Model olarak `.fbx`: Mixamo'dan inen karakter `.glb` yerine doğrudan verilir; çıkan dosya kemikleri, kaplamaları ve animasyonlarıyla tam bir `.glb` olur.

  ```text
  kimilti anim karakter.fbx hareket.kpr -o karakter.glb
  ```

  Hareket eklemeden yalnızca `.glb`'ye çevirmek için:

  ```text
  kimilti convert karakter.fbx -o karakter.glb
  ```

  Boyu metreye, yukarısı Y'ye çevrilir. Deri, malzeme rengi, kaplama, normal haritası, yüz şekilleri ve dosyanın kendi animasyonları (yüz dahil) gelir. Kaplamalar dosyanın içinde değilse yanında, `<ad>.fbm` ya da `textures` klasöründe aranır; bulunamayan raporda yazar. PNG, JPEG ve TGA okunur. Işıklar ve kameralar gelmez.
- Yüz ve eller: figür ne yapıyorsa yapsın, yanına ayrı satırlarla eklenir.

  ```text
  figür govde: kafa=kafa, gözler=sol_goz sag_goz, kaşlar=sol_kas sag_kas, ağız=agiz

  klip selam
  govde: göz-kırp
  govde: konuş "Merhaba, nasılsın?", 0.5..
  govde: ifade mutlu, 0.5..2
  ```

  | Türkçe | English | Ne yapar |
  | --- | --- | --- |
  | `göz-kırp` | `blink` | birkaç saniyede bir göz kırpar; `1..1.4` gibi kısa bir aralıkta bir kez, `sol` ya da `sağ` ile tek gözünü |
  | `konuş "..."` | `talk "..."` | ağız yazıyı ünlü ünlü söyler, `b p m` harflerinde kapanır, noktada ve virgülde durur; baş hafifçe eşlik eder |
  | `konuş` | `talk` | yazı olmadan, süre bitene kadar konuşur gibi yapar |
  | `ifade mutlu` | `face happy` | ayrıca `kızgın`/`angry`, `üzgün`/`sad`, `şaşkın`/`surprised`, `acı`/`pain`, `uyku`/`asleep`; `gülümse`/`smile` mutlu ile aynıdır |
  | `konuş "...", elleriyle` | `talk "...", with-hands` | konuşurken kollar da oynar; `anlat`/`explain` yalnız kolları oynatır |
  | `izle kus` | `watch kus` | önce gözler, sonra baş döner ve onu izler; bir parça, başka bir figür ya da `(x,y,z)` noktası |
  | `izle etraf` | `watch around` | bir yana, sonra öbür yana bakar; ayrıca `sol`, `sağ`, `yukarı`, `aşağı` |
  | `evet`, `hayır`, `omuz-silk` | `yes`, `no`, `shrug` | baş sallar, başını iki yana çevirir, omuz silker |
  | `el yumruk` | `hand fist` | ayrıca `açık`/`open`, `işaret`/`point`, `kavra`/`grip`, `başparmak`/`thumbs-up`, `gevşek`/`relaxed`; `sol` ya da `sağ` ile tek el |

  Parçalı figürde gözler, kaşlar ve ağız birer parçadır (ağzı kapalı hâlinde ince bir çizgi yap; istersen `çene=` de verilir). Hazır modelde ad yazmak gerekmez: modelin yüz şekilleri (blend shape; ARKit, VRM, Oculus ya da `blink`, `smile` gibi düz adlar) ya da adı `jaw` olan çene kemiği adından bulunur. Modelde bunlar yoksa program hangisinin eksik olduğunu söyler; `kimilti nodes model.glb` baştan gösterir.

  Baş bir boynun döndüğü kadar döner; arkada kalana bakmaz. `izle` yürürken ya da başka bir hareket sürerken de çalışır. Modelde göz kemikleri (`LeftEye` gibi) varsa gözler de döner, yoksa yalnız baş döner.

  Yüzü olan figür yaptığına kendiliğinden katılır: vurulunca acıyla buruşur, vururken kaşını çatar, kaçınırken şaşırır, kutlarken güler, `öl`'den sonra gözü kapalı kalır. `ifade` satırı yazarsan o geçerli olur.

  Figür +x'e bakmıyorsa yönünü bir kez figür satırında söyle: `figür eda: ..., yön=-x`. Örnek: `examples/bakis.kimilti`, `examples/bakis.gif`.

  Parmak kemikleri olan modellerde (Mixamo ve benzerleri) parmaklar kendiliğinden oynar: boşken hafif kıvrık durur, yumrukta kapanır, tutulan eşyayı kalınlığına göre kavrar, koşarken yarı kapanır. `el` satırı bunun yerine istediğin şekli verir. Yalnızca yüz ya da el satırı olan bir klip gövdeye dokunmaz; oyun motorunda başka bir klibin üstüne bindirilebilir. Örnek: `examples/yuz.kimilti`, `examples/yuz.gif`.
- Sarkan parçalar: pelerin, saç, kuyruk, kulak, bayrak kendiliğinden savrulur. Bir kez yazılır, her klipte geçerlidir.

  ```text
  sarkan pelerin1 pelerin2 pelerin3 -> govde
  sarkan sac1 sac2 -> kafa, sertlik=0.4
  sarkan flama1 flama2 -> direk, rüzgar=(2.5,0,0)

  klip koş, döngü
  govde: koş
  ```

  Parçaları yukarıdan aşağıya sırala; ilki `->` ile yazdığına, ötekiler bir öncekine bağlanır. Figür koşunca geride kalır, dönünce savrulur, durunca sallanıp durur; gövdenin ve bacakların içine girmemeye çalışır. Olduğu yerde koşan oyun kliplerinde de rüzgâr varmış gibi arkaya uçar. Modelde nasıl duruyorsa dinlenirken de öyle durur; klipler ayakta başlayıp ayakta bittiği için birbirine eklenir. Klip duruştan hemen sonra bitiyorsa sallanma da kısa kesilir; görmek istersen `süre` ile biraz uzat.

  `sertlik` 0 ile 1 arasındadır (`stiff`): 0 gevşek kumaş, 1 çubuk gibi. Yazmazsan addan anlar: pelerin ve etek gevşek, saç ve kuyruk orta, kulak sert. `rüzgar` (`wind`) saniyede kaç metre estiğidir, hafif hafif güçlenip azalır.

  Hazır modelde tek satır yeter: `sarkan otomatik` saç, pelerin, etek, kuyruk ve kulak kemiklerini adlarından bulur. Örnek: `examples/sarkan.kimilti`, `examples/sarkan.gif`.
- Dört ayaklılar (at, kurt ve başkaları): `figür` satırında ön ve arka bacaklar varsa aynı sözcükler hayvan gibi oynar.

  ```text
  figür govde: ön-bacaklar=sol_on_ust sag_on_ust, ön-dizler=sol_on_alt sag_on_alt, arka-bacaklar=sol_arka_ust sag_arka_ust, arka-dizler=sol_arka_alt sag_arka_alt, boyun=boyun, kafa=kafa, kuyruk=kuyruk

  klip koş
  govde: koş
  klip saldır
  govde: saldır
  ```

  Hazır, iskeletli bir hayvan modelinde tek satır yeter: `figür at: otomatik`. Kemik adları `FrontUpperLeg.L`, `hind.L.lower`, `front_thigh.L`, `Bip01 L Thigh`, `sol_arka_ust` gibi olabilir; ayak kemikleri bacaktan ayrı duran modeller de olur. Binici ile at aynı dosyadaysa, dosyadaki sırayla birer satır yaz:

  ```text
  figür adam: otomatik
  figür at: otomatik
  at: koş
  adam: bin at, üstünde
  ```

  Meshopt ile sıkıştırılmış modeller (gltfpack, gltf-transform) kendiliğinden açılır. Yazılan `.glb` sıkıştırmasızdır, bu yüzden daha büyüktür ama her motor okur; istersen sonra yeniden sıkıştır: `npx @gltf-transform/cli meshopt in.glb out.glb`. Draco ile sıkıştırılmış olanlar önce sıkıştırmasız kaydedilmeli; program bunu söyler. Örnek: `examples/binek.kimilti`, `examples/binek.gif`.

  Yürüyüşler: `yürü` (ayaklar sırayla), `tırıs`/`trot` (çapraz bacaklar birlikte), `koş` (dörtnal; bir an dört ayak da havada). Mesafe ya da `yol` yazılırsa hayvan oraya gider; durarak başlar, durarak biter. Yazılmazsa yerinde bir adım döngüsü olur, oyun motoru için kusursuz döner. Her ayak bastığı yerde kaymadan durur; sırt rampaya ve merdivene göre eğilir (`basamak=` burada da geçerli). Olduğu yerde dönmek için `dön 180`, `dön sağ 90`: hayvan yerinde adım adım döner (her 45 derece için bir adım; yere basan ayak dönerken kaymaz, dönüş ayakta durarak başlar ve biter), ardından gelen `yürü ..., devam` o yönden başlar. `devam` ile başka yöne yürümeye başlayınca da birden değil ilk adımlarında döner. Örnek: `examples/at_don.kimilti`, `examples/at_don.gif`.

  Hareketler: `bekle`, `saldır`/`bite` (atılıp ısırır), `şahlan`/`rear`, `ye`/`eat`, `ulu`/`howl`, `sarsıl`, `öl` (yana devrilir), `atla (2,0,0)`. `boyun`, `kafa`, `kuyruk` isteğe bağlıdır. Arka dizler geriye, ön dizler öne bükülür; model bükük bacakla yapılmışsa modeldeki yön kullanılır. Tek parça, iskeletli hayvanlar için yukarıdaki `otomatik` satırına bak. `saldır` iki ayaklı figürde yumruktur. Örnekler: `examples/kurt.kimilti` (11 klip), `examples/kurt.gif`, `examples/at.kimilti`, `examples/at.gif`.
- Merdiven ve eğim: yolun yüksekliği zemindir. `govde: yürü yol (0,0,0) (2,0,0) (5,0,1.8) (7,0,1.8), 0..6, basamak=0.18, bacaklar=..., dizler=...` — figür merdiveni basamak basamak çıkar; ayak bastığı yerde kaymadan durur, kalça ve diz ona yetişecek kadar bükülür. Yol basamakların ön kenarlarından geçer: ilk basamağın önünden başlar, en üst basamağın arka ucunda biter; inerken de aynıdır. `basamak=` (ya da `stairs=`) bir basamağın yaklaşık yüksekliğidir; merdivene tam sayıda basamak sığacak şekilde ayarlanır. `basamak=` yazılmazsa tırmanan kısımlar rampa sayılır. Gövde her iki durumda da dik kalır. `adım=` verilmezse her basamağa bir adım düşer, rampada adımlar eğime göre kısalır. Diz (`dizler=`) gerekir: tek parça bacak basamağa düzgün çıkamaz. Örnek: `examples/merdiven.kimilti`, `examples/merdiven.gif`.
  *In English:* heights in a walk's path are the ground. `stairs=0.18` cuts the climbing parts into steps about that high; without it they are ramps. Feet are planted and do not slide, the body stays upright, and the stride fits the steps unless you give `stride=`.
- Art arda hareket: `devam` (ya da `sonra`) bir hareketi, düğümün bir önceki hareketinin bittiği yerden başlatır. `govde: yürü (2.5,0,0), 0..3, ...` ardından `govde: koş yol (0,0,0) (2,-1.2,0) (4.5,0,0), 3..5, devam, ...` — koşu yürüyüşün bittiği yerden başlar. `git`, `yol`, `yürü`, `koş` ve `zıpla` ile çalışır. Figür bir önceki hareketin bıraktığı yöne bakmaya devam eder; arada boşluk olmadan biri ötekine geçen yürüyüş ve koşu hızlarını birden değil yumuşakça değiştirir (geçiş anında ikisinin ortalama hızında buluşurlar). Örnek: `examples/yuru_kos.gif`. `devam` ile başka yöne yürümeye başlayan figür o yöne birden değil ilk adımlarında döner (180 derecede yarım saniyede). Olduğu yerde dönmek için `dön`: `govde: dön 180, 3..4.2, devam` yürüyüşün bittiği yerde arkasına döner (her 45 derece için bir adım; ayaklar sırayla kalkar, yere basan ayağın üstünde döndüğü için o ayak kaymaz; bunun için `dizler=` verilmiş olsun), ardından gelen `yürü ..., devam` o yönden başlar. Elinde, omzunda ya da kucağında taşıdığı şey de onunla döner (`examples/donus_yuk.kimilti`). El arabası yerinde dönmez: elinde el arabası varken `dön 180` yazılırsa figür arabayı aynı sürede, döndüğü yana doğru dar bir kavisle (yarıçapı 0.6 m) itip çevirir; tekerlek yerde, eller kollarda kalır. İki kişiyle taşınan sedye de yerinde dönmez: iki taşıyıcıya da aynı anda aynı `dön` yazılırsa (`govde: dön 180, 2.6..6, devam` ve `govde2: dön 180, 2.6..6, devam`) öndeki sedyeyi dar bir kavisle (yarıçapı 1.3 metre) çevirip ikisinin arasındaki uzaklık kadar daha yürür, arkadaki `takip` ile onun izinden gelir; sonunda sedye ters yöne bakar, ikisi de sopaları bırakmaz. Yalnız biri `dön` derse ya da zamanları tutmazsa program uyarır. Onu kavisli bir yolda yürüyerek çevir: öndekine `yürü yol ...`, arkadakine `takip`. Örnek: `examples/don.kimilti`, `examples/don.gif`.
- Müziğe göre zamanlama: zamanlar vuruşla yazılabilir — `top: zıpla, 0v..1v, tekrar` her vuruşta bir zıplar. `tempo 124` satırı temposu verir; ya da `--muzik sarki.mp3` (veya `.wav`) ile kımıltı şarkının temposunu ve ilk vuruşunu kendisi bulur (süre yazılmazsa animasyon şarkı kadar sürer). `kimilti tempo sarki.mp3` yalnızca temposu söyler. Tempo; davulun bas ve trampet sırasına (backbeat) ve vuruşların ikişer/dörder mi yoksa üçer mi gruplandığına bakarak seçilir (üçleme hi-hat'li şarkılarda yanılmamak için). Yine de yarısı ya da iki katı bulunursa `tempo iki-kat` ya da `tempo yarım` yaz; ilk vuruş şarkıdan alınmaya devam eder (ya da `tempo 172` gibi kendin ver). Örnek: `examples/muzik.kimilti`, `examples/ornek_sarki.wav`, `examples/muzik_sesli.mp4`. Örnek şarkıların hepsi `tools/make_songs.py` ile sıfırdan üretilir (sentetik davul, bas ve akor).
- Şarkının bölümleri: `top: zıpla 1.6, 0v..1v, tekrar, coşku` — kımıltı şarkının sakin ve coşkulu kısımlarını (kıta, nakarat) bulur; hareket en coşkulu kısımda yazdığın boyda, en sakin kısımda onun yaklaşık üçte biri kadar olur. Her tekrarın başladığı yere dönmesi gerekir: `zıpla`, `nabız`, `salla`, `titre` ile ya da `git-gel` ekleyerek kullanılır; `davula` ile birlikte de çalışır. `kimilti tempo sarki.mp3` bulunan bölümleri listeler. Baştan sona aynı giden şarkıda hareket hep tam boydadır. Örnek: `examples/nakarat.kimilti`, `examples/nakaratli_sarki.mp3`, `examples/nakarat_sesli.mp4`.
  *In English:* `energy` makes a motion bigger in the song's loud parts and smaller in its quiet ones; `kimilti tempo song.mp3` lists the parts it found.
- Davula uyma: `kalp: nabız 0.35, davula` — şarkının her bas davul vuruşunda bir kez atar; vuruş ne kadar güçlüyse o kadar büyür. Düzenli vuruş ızgarası yerine şarkının kendi davul kalıbını izler (rap/trap'te 808 kalıbı gibi). `zıpla`, `nabız`, `salla`, `titre`, `git`, `döndür`, `ölçekle` ile çalışır; `--muzik` gerekir.
- Yürüyüş örneği: `examples/yuru.kimilti`, `examples/yuru.gif`.
- Yerinde yürüyüş: `klip yürü, döngü` içinde mesafesiz `yürü` ve `koş` adımın ortasından başlar, dikişsiz döner; iki ayak da her adımda aynı kadar kalkar. `döngü` yazılmazsa ayakta başlar ve ayakta biter.
- Silah tutuşları: `duruş` (İngilizcesi `stance`) silahı karakterin eline verir ve klip boyunca öyle tutar. Altında ne varsa (`bekle`, `yürü`, `koş`, `oyna`) sürer. İki kollu bir figür gerekir.

  ```
  klip koş_tüfek, döngü
  adam: koş
  adam: duruş tüfek tufek

  yön koş_tüfek, sol geri
  ```

  | Duruş | İngilizcesi | Ne yapar |
  |---|---|---|
  | `duruş tabanca silah` | `stance pistol silah` | iki eliyle öne doğrultur |
  | `duruş tüfek tufek` | `stance rifle tufek` | omzuna dayar, öbür eli namlunun altında |
  | `duruş kılıç kilic` | `stance sword kilic` | kılıcı önünde kaldırır |
  | `duruş kılıç-kalkan kilic kalkan` | `stance sword-shield kilic kalkan` | kalkan önde, kılıç geride |
  | `duruş yumruk` | `stance fists` | yumruklarını yüzünün önüne kaldırır |

  Nesnenin adı yazılmazsa eli boş aynı duruşu alır. `hazır` silahı indirir, `sol` solak yapar. Namlu, karakter koşarken sallansa da önüne bakar. Yerinde duran klipte bir ayağını öne atar.

  Silahın nereden tutulacağı biçiminden anlaşılır: tabanca aşağı sarkan sapından, kılıç alt ucundan, tüfek arkasına yakın. Yanlış tutarsa `kabza=(x,y,z)` ile tutulacak noktayı, silahın sahnede durduğu yere göre yaz. Tabanca ve tüfek sahnede yatay durmalıdır.

  Tabanca ve tüfek duvara, sandığa, kapıya girmez: namlu değmeden hemen önce kendiliğinden göğse çekilir, önü açılınca yine nişan alır. Başka figürler ve zemin sayılmaz; yerinde adım atan döngülerde de bakılmaz, çünkü orada karakteri oyun taşır. Ne olursa olsun nişanda kalsın istersen `sabit` (`fixed`) yaz: `duruş tüfek tufek, sabit`. Ölenin düşen silahı da nesnenin içine değil yanına düşer.

  Elde silah varken `aç kapi` ve `kapat kapi` boş elle yapılır: öbür el silahı göğse çeker (kılıcı yana indirir), kapı açılınca yine nişan alır. Merdivende ve rampada namlu eğime göre yukarı ya da aşağı bakar, düzlükte doğrulur:

  ```
  klip baskın
  govde: duruş tüfek tufek
  govde: aç kapi, 0..1.5
  govde: yürü yol (0,0,0) (0.5,0.22,0) (2.1,0.25,0) (3.9,0.25,1.08) (4.8,0.25,1.08), 1.5..6.6, basamak=0.18, devam
  ```

  Örnek: `examples/baskin.kimilti`, `examples/baskin.gif`.

  Silah eldeyken bomba, dipçik ve bıçak:

  | Satır | İngilizcesi | Ne yapar |
  |---|---|---|
  | `fırlat bomba (6,0,0), kemerden` | `throw bomba (6,0,0), from-belt` | boş eliyle belinden alıp atar |
  | `dipçik` ya da `dipçik eda` | `butt` | tüfeğin dipçiğiyle, tabancada kabzayla vurur |
  | `bıçakla bicak` ya da `bıçakla bicak eda` | `knife bicak` | belinden çeker, saplar, yerine koyar |
  | `tut bicak, kemerden` / `bırak bicak, kemere` | `hold ..., from-belt` / `put-down ..., to-belt` | alır, elinde tutar / geri takar |

  Öbür el bu sırada silahı göğse yakın tutar, iş bitince yine nişan alır. Nesne klibin başından beri belinde asılı durur; silah yoksa sağ eliyle alır. `yürü` ve `koş` sürerken de olur. Siperden atmak için `gözetle` ile aynı zamana yaz; `gözetle` yazmazsan saklandığı yerden yalnızca atarken doğrulur:

  ```
  klip siperden_bomba
  govde: duruş tüfek tufek
  govde: siper sandik, 0..0.8
  govde: gözetle sandik, 1..3, devam
  govde: fırlat bomba (4,0,0), kemerden, 1..2.6
  ```

  `dipçik eda` ve `bıçakla bicak eda` sonuna `vur eda` gibi karşılık alır: `öl`, `savun`, `kafa`. Bombanın elden çıktığı an `extras.kimilti.throws` içindedir (`time`, `thing`); patlamayı oyun ona göre yapar. Örnek: `examples/bomba.kimilti`, `examples/bomba.gif`.

  Süre yazılırsa duruşlar birbirine yumuşakça geçer: `adam: duruş tüfek tufek, hazır, 0..0.4` ve altına `adam: duruş tüfek tufek, 0.4..`. Silah klip boyunca eldedir. `ateş 3` silahı her atışta geri teptirir. `savur`, `vur` gibi hareketler kolları kendi süresince alır, sonra duruş geri gelir. Aynı nesne için ayrıca `tut` yazılmaz.

  Böyle bir klipten `yön`, `dönüş` ve `geçiş` ile yapılan klipler de silahı tutar. Örnek: `examples/silahli.kimilti`, `examples/silahli.gif`.
  *In English:* `adam: stance rifle tufek` keeps the weapon in hand and aimed over whatever else the clip does; `ready` lowers it, `left` swaps hands, `grip=(x,y,z)` says where it is held.
- Silah çekme ve şarjör: `silah-çek` silahı karakterin üstünden alıp eline getirir, `kılıfla` geri koyar, `kuşan` üstünde taşır. Silahlar `duruş` satırındaki gibi yazılır.

  ```
  klip silah_değiştir
  adam: bekle
  adam: kılıfla tüfek tufek sarjor, 0.2..1.2
  adam: silah-çek tabanca silah, 1.3..1.9
  ```

  | Satır | İngilizcesi | Ne yapar |
  |---|---|---|
  | `kuşan tüfek tufek` | `wear rifle tufek` | silah klip boyunca üstünde durur, kolları serbesttir |
  | `silah-çek tüfek tufek, 0.2..1.2` | `draw rifle tufek` | o ana kadar üstünde, sonra elinde ve nişanda (`hazır` ile indirilmiş) |
  | `kılıfla tüfek tufek, 0.2..1.2` | `holster rifle tufek` | elindeki silahı yerine koyar |
  | `doldur, 1..3` | `reload` | öbür eliyle şarjörü çıkarır, belinden yenisini takar |

  Tabanca sağ kalçada, tüfek sırtta, kılıç sol kalçada, kalkan sırtta durur; `sol` yazılırsa yerleri de yer değiştirir. Yerleri karakterin bedenine göre bulunur. Süre yazılmazsa çekme 0.6-1 saniye, doldurma 1.9 saniye sürer. Birini çekip başkasını kılıflamak aynı klipte olur; yürürken ve koşarken de çalışır.

  Şarjör ayrı bir parçaysa silahın adından sonra yaz: `duruş tüfek tufek sarjor`. Sahnede silaha takılı yerinde durmalıdır; silahla birlikte gider, `doldur` sırasında ele geçer. Şarjör parçası yoksa el aynı hareketi boş yapar. Silaha `bağla` ile bağlı bir şarjörü `doldur sarjor` ile de söyleyebilirsin.

  Örnek: `examples/kusam.kimilti`, `examples/kusam.gif`.
  *In English:* `draw` takes a weapon from the body into its stance, `holster` puts it back, `wear` keeps it there, `reload` changes the magazine.
- Vurulma ve ölme: `sarsıl` ve `öl` satırına darbenin nereden geldiği ve nereye değdiği eklenir. Yönler, vurulanın kendisine göredir.

  ```
  adam: sarsıl, arkadan, kafa
  adam: öl, soldan
  ```

  | Ek | İngilizcesi | Hangisinde |
  |---|---|---|
  | `önden` (yazılmazsa bu), `arkadan`, `soldan`, `sağdan` | `from-front`, `from-behind`, `from-left`, `from-right` | ikisinde |
  | `kafa`, `karın` | `head`, `belly` | ikisinde |
  | `bacak`, `omuz` | `leg`, `shoulder` | `sarsıl` (sağı; `soldan` ile solu) |
  | `hafif`, `sert` | `light`, `hard` | `sarsıl` |
  | `dizüstü` ya da `bacak` | `on-knees`, `leg` | `öl`: önce dizlerine çöker, sonra yüzüstü düşer |
  | `savrularak` | `blown` | `öl`: patlamayla geriye uçar |

  `öl` önden sırtüstü, arkadan yüzüstü, soldan sağ yanına düşürür; `kafa` bir anda, `karın` karnını tutarak. Elinde `duruş` ile silah varsa silah düşer ve yerde yatar; `kuşan` ile üstünde olan kalır. `sarsıl` silahlı nişanı sarsar, silahı düşürmez; yürürken ve koşarken de oynar.

  Ardından yazılan `doğrul, ..., devam` düştüğü gibi kalkar. Ayrı bir klipte nasıl yattığını söyle: `doğrul, yüzüstü` ya da `doğrul, soldan` (soldan vurulup sağ yanına düşen). `savrularak` uçan, başladığı yerden uzağa düştüğü için aynı klipte `doğrul` almaz.

  At sırtındayken `öl, soldan` sağ yana, `öl, sağdan` sol yana düşürür. Dört ayaklılarda yalnız `öl, soldan` ve `öl, sağdan` fark eder (hangi yanına devrileceğini söyler); öbür ekleri yazarsan program etkisi olmadığını söyler. Örnek: `examples/vurulma.kimilti`, `examples/vurulma.gif`.
  *In English:* `hit` and `die` take where the blow comes from and what it strikes; a weapon in hand drops when its holder dies, and `get-up` starts from the way one fell.
- Siper: karakter önündeki nesnenin arkasına saklanır. Ne kadar eğileceği, nereden bakacağı nesnenin boyundan ve kenarlarından ölçülür.

  ```
  adam: siper sandik, 0..0.8
  adam: siperden-ateş sandik 2, 1..3
  adam: gözetle sandik, sol, 3.3..5.5
  adam: kalk, 5.8..6.6
  ```

  | Yaz | İngilizcesi | Ne yapar |
  |---|---|---|
  | `siper sandik` | `cover` | başı görünmeyecek kadar çöker, orada kalır |
  | `siper sandik, döngü` | `cover ..., loop` | siperde bekler |
  | `gözetle sandik` | `peek` | çıkıp iki yana bakar, geri saklanır |
  | `siperden-ateş sandik 3` | `cover-fire` | çıkıp o kadar ateş eder, geri saklanır |
  | `siperden-çık sandik` | `leave-cover` | doğrulur; aynı klipte `kalk` da olur |

  `gözetle` ve `siperden-ateş` yan yazılmazsa nesnenin üstünden, üstüne yetişemezse yakın kenarından çıkar. `sol` ya da `sağ` (`left`, `right`) o kenarı seçtirir. Figür nesnenin yaklaşık 60 cm gerisinde dursun; nesne insan boyundaki bir figür için en az 80-85 cm yüksek olsun, alçaksa `yat`. Kenar uzaksa program ne kadar yaklaşacağını söyler. `gözetle` ve `siperden-ateş` siperde başlayıp siperde biter, yani ayrı klipler oyunda art arda eklenir.

  Silah için klibe `duruş tüfek tufek` ekle: saklanırken silahı göğsüne çeker, çıkınca nişan alır. Atış anları öteki `ateş` gibidir.
- Siperden, yerden ya da oturduğu yerden doğrudan başka bir şeye geçer; araya `kalk` yazmak gerekmez:

  ```
  adam: siper sandik, 0..0.8
  adam: koş (-4,0,0), 1.2..2.6
  ```

  `yürü` ve `koş` ilk adımlarda doğrulur, geri gidecekse dönerek kalkar. `öl` bulunduğu yerden düşürür: siperde nesnenin içine değil yana ya da geriye, yatarken olduğu yere yığılır, sandalyede öne ya da (`soldan`, `sağdan`) yana devrilir. `sarsıl`, `ateş`, `selamla` gibi üst beden hareketleri otururken, yatarken ve siperdeyken duruşu bozmadan oynar. Siperden sipere çömelik geçmek için `sinsi (-3,0,0), alçak` yaz (gideceği yöne döner), ardından `siper duvar, ..., devam`.
  *In English:* from cover, the ground or a seat a figure goes straight into what comes next; `sneak (-3,0,0), low` turns and goes there crouched.
- Yaralı ve yardım: `topalla 3` 3 m gider, `topalla (2,0,1)` o yöne döner, tek başına yerinde döner. `sar` ile `sar, karın` yürürken de olur.

  ```
  klip kurtarma
  eda: öl, 0..1.4
  adam: sürükle eda 1.5, 1.6..
  ```

  `sürükle` için adam yatanın başucunda, ayaklarına doğru baksın; uzaksa program ne kadar yaklaşacağını söyler. Öbürü sırtüstü yatmalıdır (`öl`); klipte daha önce hiçbir şey yapmıyorsa baştan beri yatıyor sayılır. Adam eğilir, tutar, çeker, bırakır; süreyi yazmazsan yola göre kendiliğinden çıkar. Sonra öbürü `doğrul, ..., devam` ile kalkabilir. `sar eda` için yatanın yanına, karnının hizasına yürüt. Elinde silah olan önce onu yerine koysun (`kılıfla`). Örnek: `examples/yarali.kimilti`, `examples/yarali.gif`.
- Yatma ve alçaktan gitme: `yat` (`prone`) yüzüstü yatırır, `yat, döngü` yatarak bekletir, `sürün` (`crawl`) yerinde ya da `sürün 2` ile 2 m süründürür. Aynı klipte sonra `doğrul, ..., devam` kalkar; ayrı klipte `doğrul, yatarken` (`get-up, from-prone`) yaz. Yatarken ateş: `yat, döngü` ile birlikte `duruş tüfek tufek` ve `ateş`. `sinsi, alçak` (`sneak, low`) iyice çömelerek yürür, `çömel, döngü` çömelmiş bekler. Örnek: `examples/siper.kimilti`, `examples/siper.gif`.
  *In English:* `cover crate` hides behind a thing, as deep as it is high; `peek` and `cover-fire` come out over it or round its side and go back. `prone`, `crawl` and `sneak, low` keep it down.
- Geçiş klipleri: bir klipten ötekine sıçramadan geçmek için tek satır yeter.

  ```text
  klip bekle, döngü
  adam: bekle
  klip yürü, döngü
  adam: yürü
  klip koş, döngü
  adam: koş

  geçiş bekle -> yürü -> koş -> bekle
  geçiş koş -> yürü, 0.6
  ```

  Her ok bir klip olur ve adı ikisinden gelir: `bekle_yürü`, `yürü_koş`, `koş_bekle`, `koş_yürü`. Geçiş, birinci klibin ilk karesinden (döngü değilse son karesinden) başlar, ikincinin ilk karesinde biter. Oyunda döngünün turu bitince geçişi, o da bitince ikinci klibi başlat. Adımlar durmadan sürer, basan ayak kaymaz. Süreyi yazmazsan bir çift adım kadar sürer.

  Hız geçiş boyunca eşit eşit değişir: `extras.kimilti.speeds` baştaki ve sondaki hızı verir (m/s). Oyunda karakteri buna göre taşı, yoksa ayaklar kayar. İki klip de olduğu yerde kalmalıdır (mesafesiz yürüyüş ya da `yerinde`). İki ve dört ayaklılarda, `oyna` ile alınan animasyonlarda da çalışır; yüz hareketleri geçişe girmez. Örnek: `examples/gecis.kimilti`, `examples/gecis.gif`.
  *In English:* `transition walk -> run` adds a clip `walk_run` from one to the other: steps go on, standing feet do not slide, and the speed changes evenly between the two `speeds`.
- Dönüş klipleri: `dönüş` (İngilizcesi `turn`) bir klibin sağa ve sola dönenlerini yapar. `figür` satırı gerekir.

  ```
  dönüş bekle yürü koş, sol sağ
  dönüş bekle, sol 180
  dönüş yürü, sağ 30
  ```

  Adları klipten ve yönden gelir: `bekle_sol`, `yürü_sağ`, `bekle_sol_180`, `yürü_sağ_30`. Yürürken ya da koşarken kıvrılanların sonuna, öteki döngüler gibi `_loop` eklenir (`yürü_sağ_loop`); Godot bunları kendiliğinden döngüye alır.

  Duran klip olduğu yerde adım adım döner: önce baş bakar, sonra gövde ve ayaklar gelir. Sayı yazmazsan 90 derece döner. Klip dönmüş halde biter; ne kadar döndüğü `extras.kimilti.turn` alanındadır (derece, sol artı). Oyunda klip bitince karakteri o kadar çevir ve yumuşatmadan `bekle` klibine geç. Karakteri klip boyunca oyun çevirecekse `yerinde` ekle: o zaman klip başladığı yöne bakarak biter, oyun karakteri `turn_speed` hızıyla çevirir.

  Yürüyen ya da koşan klip (mesafesiz, döngülü) viraja yatar ve kıvrılarak gider. Buradaki sayı saniyede kaç derece döndüğüdür; yazmazsan hıza göre seçilir. Oyunda karakteri `speed` hızıyla ilerletirken saniyede `turn_speed` derece çevir (sol artı), yoksa ayaklar kayar. `radius` çizdiği dairenin yarıçapıdır (metre). Dönüşün hızı düz yürüyüşle aynıdır, adımlar da aynı anda basar; ikisi arasında her an geçilebilir.

  İki ve dört ayaklılarda, `oyna` ile alınan animasyonlarda ve `bağla` ya da `tut` ile elde duran eşyayla da çalışır; yüz hareketleri dönüşe girmez. Örnek: `examples/donus.kimilti`, `examples/donus.gif`.
  *In English:* `turn idle walk, left right` adds `idle_left`, `walk_right`...: a standing clip steps round by `turn` degrees (turn the figure by that much when it ends), a walking one goes along a curve while the engine turns it by `turn_speed` degrees a second (left is +).
- Yön klipleri: `yön` (İngilizcesi `direction`) yürüyen ya da koşan bir klibi başka yöne götürür. Karakterin göğsü ve başı önüne bakmayı sürdürür; nişan alırken, kılıç dövüşünde, düşmanı gözden kaçırmadan çekilirken işe yarar. `figür` satırı gerekir.

  ```
  yön yürü koş, sol sağ geri
  yön koş, hepsi
  ```

  | Yön | İngilizcesi | Klibin adı |
  |---|---|---|
  | `sol`, `sağ` | `left`, `right` | `koş_yan_sol`, `koş_yan_sağ` |
  | `geri` | `back` | `koş_geri` |
  | `sol-ön`, `sağ-ön` | `front-left`, `front-right` | `koş_sol_ön`, `koş_sağ_ön` |
  | `sol-geri`, `sağ-geri` | `back-left`, `back-right` | `koş_sol_geri`, `koş_sağ_geri` |
  | `hepsi` | `all` | yedisi birden |

  Klip mesafesiz, döngülü ve öne doğru olmalıdır. Kalça gittiği yöne döner, bel geri çevirir. Yana ve geriye adımlar kısalır, hız da onunla azalır. Oyunda karakteri döndürmeden, `extras.kimilti.way` yönünde `speed` hızıyla taşı (`way` karakter `front` yönüne bakarken geçerlidir). Adım süresi düz klibinkiyle aynıdır.

  Beli ayrı olmayan karakterler (gövdesi tek parça olanlar, dört ayaklılar) yana kısa adımlarla, ayaklarını birbirine çarpmadan gider. `oyna` ile alınan animasyonlarla ve elde duran eşyayla çalışır. `gerile` ve `yanla` ise kendi başına, temkinli ve yavaş adımlardır. Örnek: `examples/yonler.kimilti`, `examples/yonler.gif`.

  `gerile` ve `yanla` klipleri `geçiş` ve `dönüş` satırlarında da kullanılabilir. Öne gitmeyen dönüşlerde yön `way`, geçişlerde baştaki ve sondaki yön `ways` alanında yazar.
  *In English:* `direction walk run, left right back` adds `walk_side_left`, `walk_back`...: the same steps that way while the chest and head face ahead. Move the figure along `way` at `speed`, without turning it.
- Oyun motorları için klip bilgisi: her animasyonun `extras.kimilti` alanında yazar.

  ```text
  { "loop": true, "speed": 1.42, "front": [1, 0, 0], "step": 0.5, "seat": 0.45 }
  ```

  `loop` klibin döngü olup olmadığı. `speed` yerinde yürüyen kliplerde (mesafesiz `yürü`, `koş`, `gerile`, `yanla`, `tırman`, `yüz`...) ayakların yerdeyken gittiği ortalama hız, saniyede metre: karakteri bu hızla yürütürsen adımlar yerinde durur. Yol alan ya da yürümeyen kliplerde 0. `front` figürün önü (.glb eksenlerinde, Y yukarı), `step` bir adımın saniyesi (yürümüyorsa yoktur), `seat` yalnız oturma ve kalkmada kalçanın yüksekliği.
  *In English:* every animation says in `extras.kimilti` whether it loops, how fast its feet go over the ground (m/s, 0 unless it steps on the spot), which way the figure faces, how long a step takes and how high it sits.
- Godot'ta kullanma: `.glb` dosyasını proje klasörüne sürükle, sahneye ekle. Klipler `AnimationPlayer` içinde kendi adlarıyla durur: `$adam/AnimationPlayer.play("yürü")`. Sürekli dönecek klipleri `klip yürü, döngü` diye yaz; Godot onu kendisi döndürür, adı yine `yürü` olur. glTF'de döngü bilgisi olmadığı için dosyada klibin adı `yürü_loop` yazılır; başka motorlarda bu adla görünür ve döngüyü orada açman gerekir. Godot 4.5 ile denendi.
  Godot dosyayı içeri alırken animasyonu inceltir: aynı hızda giden anahtarları yön değiştirse bile atar, bu yüzden kavisli bir `yol` (araba, kuş) 10-20 cm sapar. `--godot` ile çıktının yanına `araba.glb.import` da yazılır; Godot bunu okuyup inceltmeyi kapatır. Godot klipleri ayrıca saniyede yalnızca 30 anda okur; vuruş, atış, ateş gibi çok hızlı anlar bunların arasında kalır (tekmelenen top bir an 19 cm geride görünür). Aynı dosya bunu 120'ye çıkarır; ölçülen en büyük fark 3 cm'ye iner. Dosyayı Godot'ta zaten açtıysan bunun yerine: dosyayı seç, Import sekmesinde Animation > FPS'i 120 yap, "Advanced..." aç, AnimationPlayer'ı seç, Optimizer'ı kapat, "Reimport". Önceden varolan `.import` dosyasına dokunulmaz, program uyarır.
  *In English:* drop the `.glb` into a Godot project. Godot's importer thins out keys and bends curved paths by 10-20 cm; it also reads clips at 30 moments a second, so a kicked ball is up to 19 cm late for an instant. `--godot` writes `out.glb.import` beside the file to turn the first off and set the second to 120 (or set Animation FPS to 120 and turn off Optimizer for the AnimationPlayer in Godot's advanced import settings). `clip walk, loop` is written as `walk_loop`, which Godot loops by itself and shows as `walk`. Tested with Godot 4.5.
- Klipler: `klip bekle`, `klip selamla`, `klip tara` ile aynı dosyaya ayrı animasyonlar yazılır; oyun motoru hangisini isterse onu oynatır. `--clip selamla` önizlemeyi o klipten çizer. Örnek: `examples/robot_klipler.kpr`.
- Bağlı parçalar varsayılan olarak ebeveyniyle buluştukları yerden (eklemden) döner; menteşe yazmak gerekmez.
- Esnek deri: tek parça bir gövde kemiklerle bükülür. `kemik ust_kol (0,0,1.1) (1.35,0,1.1)`, `kemik on_kol (1.35,0,1.1) (2.7,0,1.1) -> ust_kol`, `deri kol: ust_kol on_kol` — ağırlıklar otomatik hesaplanır, kol dirsekten kıvrılır. Örnek: `examples/kol.kpr`, `examples/kol.gif`.
- Kamera: sculta-tr'nin `camera(...)` ile koyduğu kameralar da hareket ettirilebilir; `kam: bak araba` ile hep bir nesneye (ya da noktaya) bakar. `--camera kam` önizlemeyi o kameranın gözünden çizer. Örnek: `examples/pist_kamera.kpr`, `examples/pist_kamera.gif`.
- Hareketli GIF önizleme (`--gif`, `--gif-fps`, `--gif-size`): döngüde oynar, telefonda da açılır. Hem GIF hem PNG modeli kendi renkleriyle gösterir: kaplama resimleri (PNG, JPEG), nokta renkleri, saydamlık. WebP ve KTX2 kaplamalar önizlemede görünmez, program bunu uyarıyla söyler; `.glb` içinde yerlerinde dururlar. Örnekler: `examples/oda.gif`, `examples/pist.gif`.
- 3B sayfa: `--html sayfa.html` hareketli sahneyi, onu gösteren küçük izleyiciyi ve `--muzik` ile verilen şarkıyı tek dosyada bir web sayfası yapar. Tarayıcıda çift tıklayınca açılır; internet ya da kurulum istemez. Fareyle ya da parmakla çevrilir (iki parmak ya da sağ tuş kaydırır, tekerlek yaklaştırır, çift tıklama başa döndürür; adresin sonuna `#klip_adı` yazılırsa o kliple açılır), klipler düğme olur, nota düğmesi şarkıyı açar ve hareket şarkıyı izler. Kamera hareket edeni takip eder. iPhone'da Dosyalar uygulamasından değil, bir web adresinden açılmalı. KTX2 kaplamalar sayfada düz renk görünür.
  *In English:* `--html page.html` writes one web page with the scene in 3D, its clips as buttons and the song; it needs no network.
- Aynı girdi her zaman aynı baytları verir. Örnek sahne ~17 ms; program ~3,9 MB.

Yol örneği: `examples/pist.sculta` + `examples/pist.kpr` (pistte dönen araba, dalgalı rotada uçan kuş). Yol haritası: [ROADMAP.md](../ROADMAP.md).

`kimilti spec` dilin tamamını yazdırır; `kimilti nodes sahne.glb` hareket ettirilebilecek parça adlarını listeler.

## Kredi / Credit

kımıltı'yla ürettiğin `.glb`, `.gif` ve `.mp4` dosyaları senindir; istediğin gibi kullanabilirsin.
Kredi vermek zorunlu değil, ama "Made with kımıltı" yazarsan çok seviniriz. Örnek kredi satırı:

> Animation: made with kımıltı — github.com/cykaan/kimilti

Dosyalar küçük bir imza taşır; görüntüyü değiştirmez, yalnızca dosyanın içine bakan görür:
`.glb` dosyasında `asset.generator = "kimilti <sürüm>"` (girdi Forma'dan geldiyse eski üretici
`asset.extras.source_generator` içinde kalır), `.gif` dosyasında bir yorum bloğu
("Made with kımıltı (kimilti <sürüm>)"). Başarılı bir çıktıdan sonra komut satırında, oturum başına
bir kez, tek satırlık nazik bir not çıkar; `--quiet`, `--json` ya da `KIMILTI_NO_CREDIT=1` ile
kapanır. Not, `LANG` (ya da `KIMILTI_LANG`) `tr` ile başlıyorsa Türkçedir.

The files you make with kımıltı are yours. Credit is never required, but a "Made with kımıltı"
line is appreciated. The files carry a small signature in their metadata only (never in the
picture), and a one-line note is shown once per terminal session; turn it off with `--quiet`,
`--json` or `KIMILTI_NO_CREDIT=1`.

Rozet / Badge — açık zemin için / for light backgrounds:
![Made with kımıltı](../assets/made-with-kimilti.svg)
koyu zemin için / for dark backgrounds:
![Made with kımıltı](../assets/made-with-kimilti-dark.svg)

Markdown:

```markdown
[![Made with kımıltı](https://raw.githubusercontent.com/cykaan/kimilti/main/assets/made-with-kimilti.svg)](https://github.com/cykaan/kimilti)
```

HTML (açık ve koyu temaya kendiliğinden uyar / follows light and dark themes):

```html
<a href="https://github.com/cykaan/kimilti">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/cykaan/kimilti/main/assets/made-with-kimilti-dark.svg">
    <img alt="Made with kımıltı" src="https://raw.githubusercontent.com/cykaan/kimilti/main/assets/made-with-kimilti.svg" height="28">
  </picture>
</a>
```

PNG sürümleri de var / PNG versions: `assets/made-with-kimilti.png`, `assets/made-with-kimilti-dark.png`.
Rozeti ve "Made with kımıltı" ifadesini kullanmak için izin gerekmez ([TRADEMARKS.md](../TRADEMARKS.md)).

## Lisans / License

kımıltı (kimilti) — Copyright (c) 2026 Kaan (github.com/cykaan) ve kımıltı katkıcıları.

kımıltı, MIT ([LICENSE-MIT](../LICENSE-MIT)) veya Apache-2.0 ([LICENSE-APACHE](../LICENSE-APACHE))
lisansıyla (hangisini seçerseniz) herkese ücretsizdir; açık ya da kapalı, ticari ya da değil, her
projede kullanılabilir. kımıltı'nın sizin için ürettiği `.glb`, `.gif`, `.mp4` dosyaları sizindir.
Gönderdiğiniz katkılar aynı lisansla kabul edilir ([CONTRIBUTING.md](../CONTRIBUTING.md));
"kımıltı" (ve "kimilti") adı ve logosu kodla birlikte lisanslanmaz ([TRADEMARKS.md](../TRADEMARKS.md)).

kımıltı (kimilti) is dual-licensed under MIT OR Apache-2.0, at your option; use it in any
project, open or closed. The files it makes for you are yours. Contributions are licensed the
same way (sign off your commits); the name is not licensed with the code.
