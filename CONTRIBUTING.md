# Katkı / Contributing

Katkılar memnuniyetle karşılanır: hata düzeltmeleri, yeni hareketler, örnekler, hata bildirimleri.
Contributions are welcome: fixes, new motions, examples, bug reports.

- **Lisans / Licence:** kımıltı, MIT OR Apache-2.0 çift lisanslıdır (LICENSE-MIT, LICENSE-APACHE);
  kullanan ikisinden birini seçer. Katkılar aynı lisansla kabul edilir: her commit'i
  `git commit -s` ile imzalamanız yeterli, ek sözleşme yok; katkınızın telif hakkı sizde kalır.
  kımıltı is dual-licensed under MIT OR Apache-2.0; users pick either.
  Contributions are accepted under the same terms, with no extra agreement: sign off each
  commit with `git commit -s` (the [Developer Certificate of Origin](https://developercertificate.org/)),
  which says you have the right to send the change under this licence. The copyright of your
  contribution stays with you.
- **Göndermeden önce / Before sending:** `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`.
- **Başka projelerden kod / Third-party code:** nereden geldiğini ve lisansını yazın; MIT OR Apache-2.0
  ile uyumlu (serbest) bir lisansı olmalı; GPL/AGPL kod eklenmez. Ses dosyası eklerken kendi ürettiğiniz ya da serbest lisanslı ses kullanın.
  Say where it comes from and under which licence (it must be
  permissive, no GPL/AGPL); audio must be your own or freely licensed.
- **Anahtarlar / Secrets:** erişim anahtarı, şifre ya da `.env` dosyası commit'lemeyin; CI her
  commit'i `python3 scripts/check_secrets.py --history` ile tarar. Bir anahtar bir kez commit'lenirse
  silinse de geçmişte kalır, iptal edilmesi gerekir. Never commit access tokens, passwords or
  `.env` files; CI checks every commit, and a key committed once must be revoked.
- **Paths:** CI fails when a file contains a path from someone's own computer (a home or user
  folder); check with `python3 scripts/check_local_paths.py`. / Dosyalarda kişisel bilgisayar
  yolları olmamalı.
- **AI tools:** contributions made with AI help are welcome; the sender signs off the commits in their
  own name. / Yapay zekâ yardımıyla yapılan katkılar kabul edilir; commit'leri gönderen imzalar.
