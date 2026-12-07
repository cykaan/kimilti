# kımıltı

**Forma-TR sahnelerine kısa bir metinle hareket ekleyen küçük, başsız (ekransız) animasyon aracı. Yapay zekâ ajanları için.**
*A tiny headless tool that adds keyframe motion to `.glb` scenes from a short script, made for AI agents.*

kımıltı, [Forma-TR](https://github.com/cykaan/forma-tr)'nin (aslı: [wrong-nebula/forma](https://github.com/wrong-nebula/forma)) yanında çalışır.
Forma ile yalnızca `.glb` dosyaları üzerinden konuşur, onun kodunu içermez.

![kımıltı ile hareketlendirilmiş bir sahne / a scene animated with kımıltı](examples/kos_tur.gif)

> Bu projenin eski adı **kipir**'di. Eski `kipir` komutu bu sürümde hâlâ çalışır (bir uyarıyla); bir sonraki sürümde kalkacak.
> *Formerly called kipir. The old `kipir` command still works in this release, with a notice.*

**Kurulum / Install:** `cargo install --git https://github.com/cykaan/kimilti` · Katkıya açık /
contributions welcome: [CONTRIBUTING.md](CONTRIBUTING.md).

Tek adımda (model + hareket; `forma` programı PATH'te olmalı ya da `--forma` ile verilmeli):

```sh
kimilti build examples/hazir.kimilti -o hazir.glb --gif hazir.gif        # tek dosya: model, '--- hareket ---', hareket
kimilti build examples/robot.forma examples/robot_klipler.kpr -o robot.glb
```

kımıltı, Forma'yı ayrı bir program olarak çalıştırır ve yalnızca onun yazdığı `.glb` dosyasını okur; iki proje birbirinin koduna bağlı değildir.

İki adımda:

```sh
forma eval --scene -o oda.glb examples/oda.forma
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
- Art arda hareket: `devam` (ya da `sonra`) bir hareketi, düğümün bir önceki hareketinin bittiği yerden başlatır. `govde: yürü (2.5,0,0), 0..3, ...` ardından `govde: koş yol (0,0,0) (2,-1.2,0) (4.5,0,0), 3..5, devam, ...` — koşu yürüyüşün bittiği yerden başlar. `git`, `yol`, `yürü`, `koş` ve `zıpla` ile çalışır. Figür bir önceki hareketin bıraktığı yöne bakmaya devam eder; arada boşluk olmadan biri ötekine geçen yürüyüş ve koşu hızlarını birden değil yumuşakça değiştirir (geçiş anında ikisinin ortalama hızında buluşurlar). Örnek: `examples/yuru_kos.gif`.
- Müziğe göre zamanlama: zamanlar vuruşla yazılabilir — `top: zıpla, 0v..1v, tekrar` her vuruşta bir zıplar. `tempo 124` satırı temposu verir; ya da `--muzik sarki.mp3` (veya `.wav`) ile kımıltı şarkının temposunu ve ilk vuruşunu kendisi bulur (süre yazılmazsa animasyon şarkı kadar sürer). `kimilti tempo sarki.mp3` yalnızca temposu söyler. Tempo; davulun bas ve trampet sırasına (backbeat) ve vuruşların ikişer/dörder mi yoksa üçer mi gruplandığına bakarak seçilir (üçleme hi-hat'li şarkılarda yanılmamak için). Yine de yarısı ya da iki katı bulunursa `tempo iki-kat` ya da `tempo yarım` yaz; ilk vuruş şarkıdan alınmaya devam eder (ya da `tempo 172` gibi kendin ver). Örnek: `examples/muzik.kimilti`, `examples/ornek_sarki.wav`, `examples/muzik_sesli.mp4`. Örnek şarkıların hepsi `tools/make_songs.py` ile sıfırdan üretilir (sentetik davul, bas ve akor).
- Davula uyma: `kalp: nabız 0.35, davula` — şarkının her bas davul vuruşunda bir kez atar; vuruş ne kadar güçlüyse o kadar büyür. Düzenli vuruş ızgarası yerine şarkının kendi davul kalıbını izler (rap/trap'te 808 kalıbı gibi). `zıpla`, `nabız`, `salla`, `titre`, `git`, `döndür`, `ölçekle` ile çalışır; `--muzik` gerekir.
- Yürüyüş örneği: `examples/yuru.kimilti`, `examples/yuru.gif`.
- Klipler: `klip bekle`, `klip selamla`, `klip tara` ile aynı dosyaya ayrı animasyonlar yazılır; oyun motoru hangisini isterse onu oynatır. `--clip selamla` önizlemeyi o klipten çizer. Örnek: `examples/robot_klipler.kpr`.
- Bağlı parçalar varsayılan olarak ebeveyniyle buluştukları yerden (eklemden) döner; menteşe yazmak gerekmez.
- Esnek deri: tek parça bir gövde kemiklerle bükülür. `kemik ust_kol (0,0,1.1) (1.35,0,1.1)`, `kemik on_kol (1.35,0,1.1) (2.7,0,1.1) -> ust_kol`, `deri kol: ust_kol on_kol` — ağırlıklar otomatik hesaplanır, kol dirsekten kıvrılır. Örnek: `examples/kol.kpr`, `examples/kol.gif`.
- Kamera: forma-tr'nin `camera(...)` ile koyduğu kameralar da hareket ettirilebilir; `kam: bak araba` ile hep bir nesneye (ya da noktaya) bakar. `--camera kam` önizlemeyi o kameranın gözünden çizer. Örnek: `examples/pist_kamera.kpr`, `examples/pist_kamera.gif`.
- Hareketli GIF önizleme (`--gif`, `--gif-fps`, `--gif-size`): döngüde oynar, telefonda da açılır. Örnekler: `examples/oda.gif`, `examples/pist.gif`.
- Aynı girdi her zaman aynı baytları verir. Örnek sahne ~17 ms; program ~0,5 MB.

Yol örneği: `examples/pist.forma` + `examples/pist.kpr` (pistte dönen araba, dalgalı rotada uçan kuş). Yol haritası: [ROADMAP.md](ROADMAP.md).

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
![Made with kımıltı](assets/made-with-kimilti.svg)
koyu zemin için / for dark backgrounds:
![Made with kımıltı](assets/made-with-kimilti-dark.svg)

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
Rozeti ve "Made with kımıltı" ifadesini kullanmak için izin gerekmez ([TRADEMARKS.md](TRADEMARKS.md)).

## Ticari lisans / Commercial licensing

kımıltı, AGPL-3.0-or-later ile herkese ücretsizdir. kımıltı'yı (ya da değiştirilmiş bir sürümünü)
kaynak kodunu açmadan kapalı bir ürünün veya hizmetin içinde kullanmak isterseniz ayrı bir ticari
lisans alabilirsiniz. İletişim: github.com/cykaan veya x.com/themightybok.

kımıltı'nın sizin için ürettiği .glb, .gif, .mp4 dosyaları sizindir; onları ticari işlerde
kullanmak için ticari lisans GEREKMEZ.

kımıltı is free for everyone under AGPL-3.0-or-later. If you want to use kımıltı (or a modified
version) inside a closed product or service without releasing your source code, a separate
commercial license is available. Contact: github.com/cykaan or x.com/themightybok.

The .glb, .gif and .mp4 files kımıltı makes for you are yours; you do NOT need a commercial
license to use them in commercial work.

## Lisans / License

kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan).

kımıltı, GNU Affero General Public License 3. sürüm ya da (isterseniz) daha sonraki bir sürümle
lisanslı özgür yazılımdır ([LICENSE](LICENSE), [COPYRIGHT](COPYRIGHT)); HİÇBİR GARANTİ olmadan dağıtılır. Değiştirilmiş
bir kımıltı'yı başkalarına (ağ üzerinden de) çalıştırırsanız, onlara kaynak kodunu sunmanız gerekir.
kımıltı'nın sizin için ürettiği `.glb`, `.gif`, `.mp4` dosyaları bu lisansa tabi değildir.
Katkılar [Katkıcı Lisans Sözleşmesi](CLA.md) ile kabul edilir ([CONTRIBUTING.md](CONTRIBUTING.md));
"kımıltı" (ve "kimilti") adı ve logosu kodla birlikte lisanslanmaz ([TRADEMARKS.md](TRADEMARKS.md)).

kımıltı (kimilti) is free software under the GNU Affero General Public License v3.0 or later. The files it
makes for you are not covered by it. Contributions go under the [CLA](CLA.md); the name is not
licensed with the code.
