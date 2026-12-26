# Sağlayıcı geliştirme ve yayın

Her hizmet dalı bağımsız bir Rust projesidir. Denemek için dalın README dosyasındaki komutlarla derle. Sadece yerel derleme için yayın anahtarı gerekmez. Uygulama resmî hizmetlerin yetkileriyle sadece Lykia yayın anahtarının imzaladığı paketleri yükler. Topluluk sayfalarını ve kataloglarını eklemek için [örnek dalını](https://github.com/JustSadY/lykia-providers/tree/example) kullan.

## Çalışma biçimi

WebAssembly modülü dosya, ağ, sistem saati, kullanıcı oturumu veya WASI erişimi almadan çalışır. Uygulama her çağrıda yeni bir örnek oluşturur. Bellek üst sınırı 64 MiB, giriş 4 MiB, çıkış 2 MiB ve paket dosyası 1 MiB ile sınırlıdır.

1. `lykia_abi()` değeri 1 olmalıdır. Modül `memory` belleğini dışa açar.
2. `lykia_alloc(size)` giriş için ayrılan belleğin konumunu verir. Uygulama UTF-8 JSON olarak `op` ve `args` alanlarını yazar.
3. `lykia_call()` üst 32 bitte yanıt adresini, alt 32 bitte UTF-8 JSON uzunluğunu verir. Sıfır, reddedilen bir çağrıyı belirtir.
4. `describe` kimliği ve görevleri bildirir. `embed` seçilen kaydın oynatıcı bilgilerini üretir. Arama destekleyen paketler ayrıca `searchUrl`, `route` ve katalog işlemlerini uygular. Hizmete giden ağ isteklerini ve kimlik bilgilerini uygulama yönetir.

## Resmî sürüm hazırlama

Sürümü `Cargo.toml` ve `descriptor.json` içinde yükselt, `cargo generate-lockfile` ile kilit dosyasını güncelle. Değişiklikleri inceleyip test et. Yayıncı, OpenSSL ve kendi bilgisayarındaki özel anahtarla dalın kökünde şu komutu çalıştırır.

```sh
python3 build.py --sign "$HOME/.config/lykia-music/publisher/providers-v1.pem"
```

Komut `provider.wasm` ve `release.json` dosyalarını oluşturur. İmza doğrudan Wasm baytlarını kapsar. Özel anahtarı depoya veya derleme çıktısına ekleme. `release.json` nesnesini ana dalın `catalog-v2.json` dosyasındaki eşleşen kaydın yerine koy. Hizmet dalındaki kaynaklar ve imzalı dosyalarla birlikte ana katalog değişikliğini atomik olarak yayımla. Eski sürümlerin kullandığı `provider.json` ve `catalog.json` dosyalarını değiştirme.

Mevcut yedi hizmet için uyumlu güncellemeler uygulama derlemesi gerektirmez. Yeni bir ayrıcalıklı hizmet kimliği, hedef alanı veya ABI sürümü için uygulamada destek eklenmesi gerekir.
