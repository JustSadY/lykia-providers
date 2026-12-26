# Lykia Music sağlayıcıları

Lykia Music 0.58 ve üzeri sürümlerde **Ayarlar → Sağlayıcılar → GitHub’dan sağlayıcı al** bölümünü aç. Kaynağı seç, izinlerini incele ve **Kabul et ve kur** ile onayla. Katalog GitHub hesabı gerektirmez. Hesap bağlantıları ve oynatma koşulları hizmete göre değişir.

## Paketler

Her hizmet kendi dalında yayımlanır. Uygulama seçilen paketin özetini doğrular. Tanım dosyalarında çalıştırılabilir kod, müzik dosyası veya kullanıcı anahtarı bulunmaz.

| Sağlayıcı | Dal | Tanım |
| --- | --- | --- |
| YouTube Music | [youtube](https://github.com/JustSadY/lykia-providers/tree/youtube) | [provider.json](https://github.com/JustSadY/lykia-providers/blob/youtube/provider.json) |
| Spotify | [spotify](https://github.com/JustSadY/lykia-providers/tree/spotify) | [provider.json](https://github.com/JustSadY/lykia-providers/blob/spotify/provider.json) |
| SoundCloud | [soundcloud](https://github.com/JustSadY/lykia-providers/tree/soundcloud) | [provider.json](https://github.com/JustSadY/lykia-providers/blob/soundcloud/provider.json) |
| Apple Music | [apple](https://github.com/JustSadY/lykia-providers/tree/apple) | [provider.json](https://github.com/JustSadY/lykia-providers/blob/apple/provider.json) |
| TIDAL | [tidal](https://github.com/JustSadY/lykia-providers/tree/tidal) | [provider.json](https://github.com/JustSadY/lykia-providers/blob/tidal/provider.json) |
| Monochrome | [monochrome](https://github.com/JustSadY/lykia-providers/tree/monochrome) | [provider.json](https://github.com/JustSadY/lykia-providers/blob/monochrome/provider.json) |
| JioSaavn | [jiosaavn](https://github.com/JustSadY/lykia-providers/tree/jiosaavn) | [provider.json](https://github.com/JustSadY/lykia-providers/blob/jiosaavn/provider.json) |

## Ek modüller

**Ayarlar → Sağlayıcılar → Depo ekle → GitHub modülü** alanında aşağıdaki bağlantılardan birini kullan. Önizlemede izinleri incele. Onay vermeden modül kurulmaz.

- [Kuzey Işıkları](https://github.com/JustSadY/lykia-providers/blob/aurora/provider.json) · Plak görünümü ve renkli mini oynatıcı. Çevrimdışı çalışır.
- [Sahil](https://github.com/JustSadY/lykia-providers/blob/sahil/provider.json) · Kendi kitaplığından canlı seçkiler, sanatçılar ve sıradaki parçalar. Kurulumdan sonra Kurulu sekmesinden sayfayı aç.
- [Gün Batımı](https://github.com/JustSadY/lykia-providers/blob/tones/provider.json) · Yumuşak tizler ve dolgun alt frekanslar. Kurulumdan sonra Ses laboratuvarı üzerinden seç.

## Kendi modülünü geliştir

[Örnek dalındaki](https://github.com/JustSadY/lykia-providers/tree/example) kitaplık sayfasını doğrudan kurabilir veya boş katalog şablonunu kendi depona kopyalayabilirsin. Topluluk modülleri uygulamada **Depo ekle → GitHub modülü** üzerinden önizlenebilir. Örnekte şarkı yoktur.

[Makine tarafından okunan katalog](catalog.json) yalnızca yukarıdaki hizmet paketlerini listeler. Her paketin SHA-256 özeti, anahtarları sıralanmış, boşluksuz UTF-8 JSON üzerinden hesaplanır. Özel hizmet paketleri Lykia Music'teki yerel bağlantıları yapılandırır. Topluluk modülleri için örnek dalının biçimini kullan.
