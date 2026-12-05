# kipir yol haritası

## Yapıldı
- [x] Taşıma, döndürme, ölçekleme; menteşe (pivot), yumuşatma, tekrar, git-gel
- [x] Kare kare önizleme resmi (PNG)
- [x] Yol boyunca hareket: noktalardan geçen yumuşak eğri, sabit hız, `kapalı` döngü, `dön` ile yöne bakma
- [x] Hareketli önizleme: döngüde oynayan GIF (`--gif`), ek kütüphane olmadan
- [x] Kamera hareketi: kameralar yolda gezer, `bak` ile bir nesneyi/noktayı izler, `--camera` ile önizleme o kameradan
- [x] İskelet zinciri: `bağla çocuk -> ebeveyn`; ölçekli parçalarda bükülme (shear) olmadan, menteşeler parçanın kendi şekline göre

## Sırada (fikirler)
1. **Esnek deri (skinning)** — tek parça bir gövdenin kemiklerle bükülmesi (dirsekte kıvrılan kol gibi); glTF'in kemik ağırlıkları.
2. **Birden fazla animasyon** — aynı dosyada "yürü", "koş", "bekle" gibi ayrı klipler.
3. **Hazır hareketler** — `salla`, `zıpla`, `titre` gibi tek kelimelik kalıplar.
