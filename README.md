# Veltora

**Veltora**, bilgisayarınız sessiz kaldığında uykuya geçen ya da kapanan ses aygıtlarını (hoparlör, soundbar, kulaklık — AUX, USB ya da kablosuz, fark etmez) uyanık tutar.

Sistem tepsisinde yaşayan küçük bir Windows uygulamasıdır. Ses çalarken hiçbir şey yapmaz; sessizlik belirlenen eşiği aştığında sanal ses mikserinin giriş hattına birkaç saniyelik, insan kulağının duyamadığı 22 kHz'lik bir tınlama bırakır. Mikser bunu etkin çıkışlara dağıtır ve bağlı aygıtların uyku sayaçları sıfırlanır.

## Özellikler

- Sistem tepsisi + sabit boyutlu küçük pencere (asla tam ekran olmaz)
- Sessizlikte 5 saniyelik ultrasonik "nabız"; ses çalarken tamamen sessiz
- Ayar: sessizlik eşiği, patlama süresi, sinyal seviyesi
- Windows açılışında başlatma seçeneği
- Türkçe / English arayüz
- GitHub Releases üzerinden sürüm denetimi
- MIT lisansı, açık kaynak

## Çalıştırma

```powershell
cargo build --release
.target\release\veltora.exe
```

Tepside kalmak için: `veltora.exe --hidden`

## Gereksinim

Voicemeeter (veya benzeri bir sanal ses mikseri) kurulu ve etkin bir çıkış hattına sahip olmalıdır.

## Kurulum (Windows)

```powershell
irm https://raw.githubusercontent.com/burkimen/veltora/main/scripts/install/install.ps1 | iex
```

## Geliştirici

Burak Sağlık — GitHub: [@burkimen](https://github.com/burkimen)

## Lisans

MIT — bkz. [LICENSE](LICENSE)
