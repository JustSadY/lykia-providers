# Lykia Music sağlayıcıları

Lykia Music 0.59 ve üzeri sürümlerde **Ayarlar → Sağlayıcılar → GitHub’dan sağlayıcı al** bölümünü aç. Kaynağı seç, izinlerini incele ve **Kabul et ve kur** ile onayla. Katalog GitHub hesabı gerektirmez. Hesap bağlantıları ve oynatma koşulları hizmete göre değişir.

## Paketler

Her hizmet kendi dalında ayrı bir Rust projesi olarak derlenir. PC ve Android aynı imzalı WebAssembly paketini kullanır. Uygulama yalnızca onayından sonra paketi indirir, imzayı doğrular ve izinleri denetler. [Derleme ve yayın](BUILD.md)

| Sağlayıcı | Dal | Derlenmiş paket |
| --- | --- | --- |
| YouTube Music | [youtube](https://github.com/JustSadY/lykia-providers/tree/youtube) | [provider.wasm](https://github.com/JustSadY/lykia-providers/blob/youtube/provider.wasm) |
| Spotify | [spotify](https://github.com/JustSadY/lykia-providers/tree/spotify) | [provider.wasm](https://github.com/JustSadY/lykia-providers/blob/spotify/provider.wasm) |
| SoundCloud | [soundcloud](https://github.com/JustSadY/lykia-providers/tree/soundcloud) | [provider.wasm](https://github.com/JustSadY/lykia-providers/blob/soundcloud/provider.wasm) |
| Apple Music | [apple](https://github.com/JustSadY/lykia-providers/tree/apple) | [provider.wasm](https://github.com/JustSadY/lykia-providers/blob/apple/provider.wasm) |
| TIDAL | [tidal](https://github.com/JustSadY/lykia-providers/tree/tidal) | [provider.wasm](https://github.com/JustSadY/lykia-providers/blob/tidal/provider.wasm) |
| Monochrome | [monochrome](https://github.com/JustSadY/lykia-providers/tree/monochrome) | [provider.wasm](https://github.com/JustSadY/lykia-providers/blob/monochrome/provider.wasm) |
| JioSaavn | [jiosaavn](https://github.com/JustSadY/lykia-providers/tree/jiosaavn) | [provider.wasm](https://github.com/JustSadY/lykia-providers/blob/jiosaavn/provider.wasm) |

## Ek modüller

**Ayarlar → Sağlayıcılar → Depo ekle → GitHub modülü** alanında aşağıdaki bağlantılardan birini kullan. Önizlemede izinleri incele. Onay vermeden modül kurulmaz.

- [Kuzey Işıkları](https://github.com/JustSadY/lykia-providers/blob/aurora/provider.json) · Plak görünümü ve renkli mini oynatıcı. Çevrimdışı çalışır.
- [Sahil](https://github.com/JustSadY/lykia-providers/blob/sahil/provider.json) · Kendi kitaplığından canlı seçkiler, sanatçılar ve sıradaki parçalar. Kurulumdan sonra Kurulu sekmesinden sayfayı aç.
- [Gün Batımı](https://github.com/JustSadY/lykia-providers/blob/tones/provider.json) · Yumuşak tizler ve dolgun alt frekanslar. Kurulumdan sonra Ses laboratuvarı üzerinden seç.

## Kendi modülünü geliştir

[Örnek dalındaki](https://github.com/JustSadY/lykia-providers/tree/example) kitaplık sayfasını doğrudan kurabilir veya boş katalog şablonunu kendi depona kopyalayabilirsin. Topluluk modülleri uygulamada **Depo ekle → GitHub modülü** üzerinden önizlenebilir. Örnekte şarkı yoktur.

[Güncel katalog](catalog-v2.json) yedi imzalı sağlayıcıyı listeler. Ek modüller ayrı JSON biçimini kullanır. [Eski katalog](catalog.json) 0.58 için korunur.
