# SoundCloud · 2.0.0

Bu dal bağımsız bir Rust projesidir. PC ve Android için aynı [provider.wasm](provider.wasm) paketi çalışır. Lykia Music 0.59 ve üstünde **Ayarlar → Sağlayıcılar → GitHub’dan sağlayıcı al** yolunu aç. İzinleri inceleyip **Kabul et ve kur** ile onayla. Hesap izinleri ayrıca verilir.

## Kaynaktan derleme

Rust ve Python 3 ile bu dalı tek başına derleyebilirsin. Lykia Music kaynak koduna, Android SDK’ya veya masaüstü derleme araçlarına ihtiyaç yoktur.

```sh
git clone --single-branch --branch soundcloud https://github.com/JustSadY/lykia-providers.git
cd lykia-providers
rustup target add wasm32-unknown-unknown
python3 build.py
```

Derleme sonucu `target/wasm32-unknown-unknown/release/lykia_soundcloud.wasm` dosyasındadır. Komut yerel çıktının boyutunu ve SHA-256 özetini yazar. Derleyici sürümü farklı olduğunda dosyanın özeti de değişebilir.

- [Paket bilgisi](descriptor.json) derleme sırasında modüle eklenir.
- [Giriş noktası](src/lib.rs) ve [oynatıcı](src/player.rs) uygulamadan bağımsızdır.
- [Yayın bilgisi](release.json) seçilen paketin kimliğini, izinlerini, özetini ve imzasını taşır.
- Eski `provider.json` yalnız Lykia Music 0.58 uyumluluğu için korunur.

[Yayın ve paket biçimi](https://github.com/JustSadY/lykia-providers/blob/main/BUILD.md) · [Tüm sağlayıcılar](https://github.com/JustSadY/lykia-providers)
