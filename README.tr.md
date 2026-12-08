 <div align="center">

# Lemmit

<img src="src-tauri/icons/icon.png" alt="Lemmit Logo" width="180">

**[English](README.md) | Türkçe**

[lemmy.world](https://lemmy.world) için Reddit benzeri bir masaüstü istemcisi.

</div>

Lemmit, Lemmy kullanıcıları için geliştirilmiş, Reddit'in masaüstü deneyimini andıran bir istemcidir. Tauri v2 kullanılarak geliştirilmiştir. Electron tabanlı uygulamalara kıyasla daha az sistem kaynağı tüketmeyi ve Arch Linux üzerinde hafif bir uygulama olarak çalışmayı hedefler.

> Lemmit, Reddit veya Lemmy projeleriyle bağlantılı değildir. Tüm veriler doğrudan lemmy.world sunucularından alınır.

## Özellikler

- Reddit benzeri kullanıcı arayüzü.
- Lemmy gönderilerini görüntüleme.
- Topluluklara göz atma.
- Tauri v2 tabanlı hafif masaüstü uygulaması.
- Arch Linux için AUR paketi.
- Electron tabanlı uygulamalara kıyasla düşük kaynak tüketimi.

## Henüz Eklenmeyen Özellikler

Proje geliştirme aşamasındadır. Bazı özellikler henüz tamamlanmamıştır veya planlama aşamasındadır.

## Kurulum

### AUR üzerinden

AUR yardımcısı kullanarak kurabilirsiniz:

```bash
yay -S lemmit
```

veya:

```bash
paru -S lemmit
```

### Kaynak koddan derleme

Öncelikle gerekli bağımlılıkların sisteminizde bulunduğundan emin olun.

Depoyu klonlayın:

```bash
git clone https://github.com/FlorexDev/lemmit.git
cd lemmit
```

Bağımlılıkları yükleyin:

```bash
npm install
```

Uygulamayı geliştirme modunda çalıştırın:

```bash
npm run tauri dev
```

Derleme yapmak için:

```bash
npm run tauri build
```

## Sorun Giderme

Uygulamayla ilgili bir sorun yaşarsanız:

1. Projenin son sürümünü kullandığınızdan emin olun.
2. Bağımlılıkların doğru şekilde yüklendiğini kontrol edin.
3. Terminal üzerinden çalıştırarak hata mesajlarını inceleyin.
4. Sorun devam ederse GitHub üzerinden bir issue açın.

## Gizlilik ve Güvenlik

Lemmit, Lemmy sunucularıyla doğrudan iletişim kurar. Kullanıcı verileri uygulamanın kendi sunucularında saklanmaz.

Hesap bilgileriniz ve diğer verileriniz, bağlantı kurduğunuz Lemmy sunucusunun gizlilik ve güvenlik politikalarına tabidir.

## Lisans

Bu proje açık kaynaklıdır. Lisans bilgileri için depodaki `LICENSE` dosyasını inceleyebilirsiniz.

