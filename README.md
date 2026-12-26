# Lykia Music örnek modülü

[Örnek sayfa](provider.json) cihazındaki kitaplıktan altı parçaya kadar gösterir. Ağ erişimi gerektirmez. Kitaplık boşsa sayfadaki arama ve kitaplık düğmelerini kullanabilirsin.

1. Lykia Music'te **Ayarlar → Sağlayıcılar → Depo ekle → GitHub modülü** alanına `https://github.com/JustSadY/lykia-providers/tree/example` adresini yapıştır.
2. İzinleri incele ve **Kabul et ve kur** ile onayla.
3. **Kurulu** sekmesinden **Kitaplığım · Örnek** sayfasını aç.

Kendi sayfanı hazırlamak için `provider.json` dosyasını kendi depona kopyala. Benzersiz bir `id` ve ad seç. Sayfa başlığını, rengini ve bloklarını düzenle.

[Boş katalog şablonu](catalog-template.json) ayrı bir geliştirme örneğidir. Katalog hazırlarken bu dosyayı kendi depona `provider.json` adıyla kaydet. Kurulumdan önce `tracks` alanına kullanmaya yetkili olduğun kayıtları ekle ve gerekli ağ izinlerini `networkHosts` alanında belirt.

[Hazır hizmet paketleri](https://github.com/JustSadY/lykia-providers)
