# Katkı / Contributing

Katkılar memnuniyetle karşılanır: hata düzeltmeleri, yeni hareketler, örnekler, hata bildirimleri.
Contributions are welcome: fixes, new motions, examples, bug reports.

- **Lisans / Licence:** kımıltı, GNU Affero General Public License v3.0 or later ile lisanslıdır
  (LICENSE). Her pull request için [CLA](CLA.md)'yı kabul etmek gerekir (pull request'teki
  kutuyu işaretlemek yeterli). Every pull request needs agreement to the CLA.
  CLA, projenin AGPL altında açık kalmasını ve gerektiğinde ticari lisansla da sunulabilmesini
  sağlar; katkınızın telif hakkı sizde kalır. The CLA keeps the project open under the AGPL and
  lets it also be offered under a commercial license when needed; you keep the copyright.
- **Göndermeden önce / Before sending:** `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`.
- **Başka projelerden kod / Third-party code:** nereden geldiğini ve lisansını yazın; AGPL-3.0
  ile uyumlu olmalı. Ses dosyası eklerken kendi ürettiğiniz ya da serbest lisanslı ses kullanın.
  Say where it comes from and under which licence; audio must be your own or freely licensed.
- **Paths:** CI fails when a file contains a path from someone's own computer (a home or user
  folder); check with `python3 scripts/check_local_paths.py`. / Dosyalarda kişisel bilgisayar
  yolları olmamalı.
- **AI tools:** contributions made with AI help are welcome; you sign the CLA for them in your
  own name. / Yapay zekâ yardımıyla yapılan katkılar kabul edilir; CLA'yı gönderen imzalar.
