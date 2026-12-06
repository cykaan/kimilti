# kipir yol haritası

## Yapıldı
- [x] Taşıma, döndürme, ölçekleme; menteşe (pivot), yumuşatma, tekrar, git-gel
- [x] Kare kare önizleme resmi (PNG)
- [x] Yol boyunca hareket: noktalardan geçen yumuşak eğri, sabit hız, `kapalı` döngü, `dön` ile yöne bakma
- [x] Hareketli önizleme: döngüde oynayan GIF (`--gif`), ek kütüphane olmadan
- [x] Kamera hareketi: kameralar yolda gezer, `bak` ile bir nesneyi/noktayı izler, `--camera` ile önizleme o kameradan
- [x] forma-tr ile tek adım: `kipir build model.forma hareket.kpr` ya da tek `.kipir` dosyası
- [x] Hazır hareketler: `zıpla`, `salla`, `titre`, `nabız`
- [x] Birden fazla animasyon: `klip ad` bölümleri ayrı glTF animasyonları olur; `--clip` ile önizleme
- [x] Esnek deri (skinning): `kemik` + `deri`; otomatik ağırlıklar, standart glTF deri (Blender/Unity/Godot okur)
- [x] Yürüyüş döngüsü: `yürü` — iki bacak sırayla, kollar karşıt, gövde ayak yerde kalacak kadar iner kalkar
- [x] Diz ve dirsek: `dizler=`, `dirsekler=` — salınan bacağın dizi bükülür, dirsekler hafif kırık
- [x] Koşu ve dönüş: `koş` (havada kalınan an) ve `yürü yol ...` ile yol boyunca dönerek ilerleme
- [x] Art arda hareket: `devam` — hareket bir öncekinin bittiği yerden başlar
- [x] İskelet zinciri: `bağla çocuk -> ebeveyn`; ölçekli parçalarda bükülme (shear) olmadan, menteşeler parçanın kendi şekline göre

## Sırada (fikirler)
1. **Ses/zaman çizelgesi** — hareketleri bir müziğin vuruşlarına göre zamanlama.
2. **Yumuşak geçiş** — yürüyüşten koşuya geçerken hızın ve adımın birden değil kademeli değişmesi; dönüşün de bir hareketten ötekine taşınması.
