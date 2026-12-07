# Lemmit

[lemmy.world](https://lemmy.world) için **Reddit görünümlü masaüstü istemcisi**. Tauri v2 ile yazıldı; Electron'a göre çok daha az RAM harcar ve Arch Linux'ta tek bir küçük ikili dosya olarak çalışır.

> Reddit veya Lemmy projesiyle bağlantılı değildir. Tüm veri, lemmy.world'ün herkese açık Lemmy API'sinden gelir.

## Özellikler

- **Hesap:** giriş/çıkış (2FA dahil), oturum hatırlanır
- **Akışlar:** Ana sayfa (katıldıkların), Popüler, Yerel, Kaydedilenler; Hot / Aktif / Yeni / Top (Gün, Hafta, Tümü) sıralaması
- **Etkileşim:** oy verme, kaydetme, kendi içeriğini silme, iç içe yorum yazma/yanıtlama, yorum sıralaması
- **Gönderi oluşturma:** başlık, bağlantı/resim, Markdown metin, NSFW işareti
- **Topluluklar:** banner'lı topluluk sayfaları, katıl/ayrıl, sol menüde topluluklarım
- **Arama:** gönderiler, topluluklar ve kullanıcılar
- **Profil ve gelen kutusu:** kullanıcı sayfaları, yanıtlar, okunmamış sayacı
- **Medya:** resim ve video gösterimi, NSFW görsellerde bulanıklık
- Açık/koyu tema, Markdown (başlık, liste, alıntı, kod, resim)

Henüz yok: özel mesajlar, gönderi/yorum düzenleme, kayıt olma (hesabı lemmy.world'den aç), anket, çoklu hesap.

## Kurulum

### AUR (Arch Linux)

```bash
yay -S lemmit        # veya paru -S lemmit
```

### Kaynaktan

```bash
sudo pacman -S --needed rust webkit2gtk-4.1 base-devel openssl librsvg
cargo install tauri-cli --locked

git clone https://github.com/florexdev/lemmit.git
cd lemmit
cargo tauri build --no-bundle
./src-tauri/target/release/lemmit
```

Geliştirme için `cargo tauri dev` yeterli; arayüz tek dosya: [`dist/index.html`](dist/index.html).

## Sorun giderme

- **Wayland/NVIDIA'da beyaz ekran:** uygulama `WEBKIT_DISABLE_DMABUF_RENDERER=1` ayarını kendisi yapar. Yine de olursa `WEBKIT_DISABLE_COMPOSITING_MODE=1 lemmit` dene.
- **Giriş yapılamıyor:** hesabının e-postasının doğrulanmış olması gerekebilir.

## Gizlilik ve güvenlik

- Uygulama yalnızca `lemmy.world` adresine API isteği gönderir (Tauri izin listesi).
- Giriş jetonu, uygulamanın yerel `localStorage` alanında saklanır; şifren saklanmaz.
- Resimler ve videolar, gönderinin işaret ettiği sunuculardan doğrudan yüklenir.

## Lisans

[MIT](LICENSE)
