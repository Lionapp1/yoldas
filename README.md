# Yoldaş

Yoldaş, Rust ve Iced ile yazılmış, Windows için yerel bir yapay zekâ sohbet uygulamasıdır. Arayüz, ağ istekleri ve uygulama mantığı Rust kodundan oluşur.

## Özellikler

- Türkçe sohbet arayüzü ve SVG tabanlı vektör ikonlar
- Google Gemini API desteği; ücretsiz kullanım kotası Google hesabı ve modele göre değişebilir
- Sohbet geçmişini işletim sisteminin yerel uygulama verileri klasöründe saklama
- API anahtarını yalnızca uygulama belleğinde tutma; anahtar diske yazılmaz
- Windows `.exe` dosyasına gömülü Yoldaş uygulama ikonu
- GitHub Actions ile Windows `.exe` derleme ve etiketli sürümlerde GitHub Release oluşturma

## Çalıştırma

Rust stable kurulduktan sonra:

```sh
cargo run --release
```

Uygulama içindeki **Ayarlar** bölümüne [Google AI Studio](https://aistudio.google.com/app/apikey) üzerinden alınan Gemini API anahtarını girin. Anahtar, uygulama kapatılınca bellekten silinir.
Sohbet mesajları yanıt üretmek için Google Gemini servisine gönderilir; ücretsiz kota ve kullanılabilir modeller Google tarafından değiştirilebilir.

## Windows `.exe` ve Release

GitHub’a gönderilen her etiketten `v` ile başlayan bir sürüm etiketi oluşturun (ör. `v0.1.0`). Actions, `Yoldas.exe` ve `Yoldas-Windows-x64.zip` dosyalarını GitHub Release’e ekler. Etiketsiz derlemeler Actions artifact’i olarak yüklenir; akış GitHub Actions ekranından elle de başlatılabilir.

## Derleme

```sh
cargo check
cargo build --release
```
