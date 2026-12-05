# kipir yol haritası

## Yapıldı
- [x] Taşıma, döndürme, ölçekleme; menteşe (pivot), yumuşatma, tekrar, git-gel
- [x] Kare kare önizleme resmi (PNG)
- [x] Yol boyunca hareket: noktalardan geçen yumuşak eğri, sabit hız, `kapalı` döngü, `dön` ile yöne bakma
- [x] Hareketli önizleme: döngüde oynayan GIF (`--gif`), ek kütüphane olmadan
- [x] Kamera hareketi: kameralar yolda gezer, `bak` ile bir nesneyi/noktayı izler, `--camera` ile önizleme o kameradan
- [x] Hazır hareketler: `zıpla`, `salla`, `titre`, `nabız`
- [x] Birden fazla animasyon: `klip ad` bölümleri ayrı glTF animasyonları olur; `--clip` ile önizleme
- [x] Esnek deri (skinning): `kemik` + `deri`; otomatik ağırlıklar, standart glTF deri (Blender/Unity/Godot okur)
- [x] İskelet zinciri: `bağla çocuk -> ebeveyn`; ölçekli parçalarda bükülme (shear) olmadan, menteşeler parçanın kendi şekline göre

## Sırada (fikirler)
1. **forma-tr ile tek adım** — forma-tr betiği ve hareket betiği tek komutta: model + animasyon birlikte.
2. **Yürüyüş döngüsü** — iki bacaklı bir iskelet için hazır `yürü` kalıbı (bacaklar sırayla, gövde hafif iner kalkar).
3. **Ses/zaman çizelgesi** — hareketleri bir müziğin vuruşlarına göre zamanlama.
