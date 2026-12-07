# Sentez Engine — Detaylı Plan

Hedef: Roblox Studio'nun iş akışına, API'sine (Luau) ve görünüşüne **1:1 yaklaşan**, ama **Roblox'a hiçbir
bağımlılığı olmayan** (sunucu yok, hesap yok, CDN yok, Roblox istemcisi yok) bir oyun motoru + editör.
Oyunlar tek bir `.exe` (veya Linux/macOS binary) olarak çıkar; Steam / itch.io'ya yüklenebilir.
Rust + egui + wgpu + gerçek Luau VM (mlua).

## 1. Referans repoların incelenmesi

| Repo | Ne öğrendik | Neyi **almadık** |
|---|---|---|
| **rustudio-org/rustudio** (ve yuxbie fork'u) | 8 crate'lik workspace (`core`, `engine`, `physics`, `render`, `player`, `net`, `account`, `profiler-ui`); egui + egui_dock arayüzü; Luau için mlua; fizik rapier3d; render wgpu; Explorer/Properties/Output/script sekmeleri, undo/redo, ribbon + menüler Studio sırasıyla (`UI-PARITY.md`); `MECHANICS.md` ile "her ayar sayısı nereden geldi" kaydı; `ENGINE-GAPS.md` ile ölçülmüş eksik API listesi; `--self-test/--screenshot/--bench` harness'i; `AGENTS.md`. | `rustudio-account` (cookie/keyring/CSRF, yayınlama), Creator Store/Toolbox, Roblox CDN'den Studio içeriği indirme, Roblox'un varsayılan player script'lerini Studio kurulumundan okuma, Team Create. Ayrıca dev `runtime.rs`/`app.rs` dosyaları ve vendored (yamalı) `mlua`/`egui` — bakım yükü; biz **upstream** crate + eklenti noktaları kullanıyoruz. |
| **chteau/rbx-native** | Çok küçük, tek sorumluluklu crate'ler (`rbx_dom`, `rbx_reflection`, `rbx_binary`, `rbx_xml`, `rbx_mesh`, `rbx_lua`…); **API dump'tan üretilen reflection** (günlük CI); `GUIDELINES.md` + `SPECS.md` + `scripts/check.sh` kapısı; `ROADMAP.md` (yapıldı / taklit / kapsam dışı); `rbxlua` gibi headless CLI'lar (CI ve yapay zekâ için ideal); tema sistemi (TOML). | Play'in gerçek Roblox istemcisini (Sober/Vinegar) başlatması, Open Cloud istemcisi, Roblox'a özgü ağ simülatörü. GPUI yerine egui istendiği için arayüz katmanı alınmadı. |

**Çıkarılan mimari kararlar**
1. **Reflection-first**: sınıf/özellik/enum/varsayılan değerler koda gömülmez; `data/api/*.json` → `sentez-reflection`.
   Roblox güncellenince tek dosya değişir (`scripts/update-api-dump.sh`). *(rbx-native'den.)*
2. **Gerçek Luau VM** (mlua + Luau) — davranış uyumu için tek gerçekçi yol. *(rustudio'dan.)*
3. **DOM saf veri**: `sentez-dom` Luau/render/egui bilmez; değişiklikler `DomEvent` kuyruğuyla yayılır.
4. **Uygulanmamış API sessizce yutulmaz**; açık hata verir + `sentez parity` ile ölçülür. *(ENGINE-GAPS fikri.)*
5. **Tek dev dosya yok**: sınıf/servis başına dosya, panel başına dosya, menüler veri dosyasında.
6. **Her şey headless çalıştırılabilir** (`sentez run`) → CI, otomatik test, yapay zekâ ajanları.

## 2. Mimari (özet — ayrıntı: ARCHITECTURE.md)
`sentez-types → sentez-reflection → sentez-dom → (sentez-luau, sentez-render) → sentez-runtime → (sentez-studio, sentez-player, sentez-cli)`.
Katmanlar tek yönlü; alt crate üst crate'i import edemez.

## 3. "Roblox bağımlılığı yok" kuralları
* Çalışma anında Roblox URL'si yok; `rbxassetid://` çözülmez (ileride yerel eşleme tablosu).
* Depoda Roblox içeriği yok; varsayılan karakter/doku/ses setini **kendimiz** (CC0) üretiriz.
* `.rbxl/.rbxm` dosyalarını **içe aktarma** (dosya formatı) serbest, Roblox sunucusuna bağlanmak yok.
* Roblox API dump'ı ve rbx-dom varsayılanları kamuya açık veri (MIT/atıf: CREDITS).
* Roblox'a özgü servisler (`MarketplaceService`, `DataStoreService`, `Players` hesap alanları) **platform
  soyutlaması** ile karşılanır: yerel dosya/SQLite, Steam bulutu, vb.

## 4. 1:1 uyum stratejisi
* **API**: dump'taki her fonksiyon için `sentez parity` yüzdesi; hedef %100 (kullanılan/anlamlı olanlar önce).
  Hata mesajları Roblox'un kelimeleriyle birebir (kullanıcılar bu metinleri arar).
* **Davranış**: Roblox dokümantasyonundan test odaklı: her API için bir Luau testi (`crates/sentez-luau/tests`).
* **Görünüş/Render**: Roblox'un kendi shader/asset'leri kopyalanmaz; ölçüm tabanlı eşleme (ekran görüntüsü
  farkı, `MECHANICS.md` benzeri "sayı nereden geldi" tablosu). Editör düzeni Studio ile aynı sırada.
* **Fizik**: rapier3d + Roblox çözücüsüne yakınlaştıran ayarlar (M3).

## 5. Milestone'lar (ayrıntı + durum: ROADMAP.md)
M0 temel ✔ · M1 wgpu render · M2 dosya formatları/Rojo klasörü · M3 fizik · M4 karakter/girdi/animasyon ·
M5 istemci/sunucu + ağ · M6 GUI sistemi · M7 servisler (Tween, Ses, DataStore, Http, Partikül, Terrain) ·
M8 editör eşitliği (gizmo, dock, terrain editörü, plugin API, LSP) · M9 dağıtım (Steam) · M10 doğruluk araçları.

## 6. Organizasyon kuralları
* `data/` = tüm yapılandırma (TOML/JSON). Rust'ta renk/menü/sınıf adı sabiti yok.
* Yeni özellik = yeni dosya + `register` satırı; çekirdek dosyalar değişmez.
* `AGENTS.md` yapay zekâ ajanları için tarif tablosu içerir.
* `scripts/check.sh` (fmt + check + test + parity) her değişikliğin kapısı; CI 3 işletim sisteminde.

## 7. Risk listesi
| Risk | Önlem |
|---|---|
| Roblox API'si çok geniş (≈3200 fonksiyon, ≈940 sınıf) | Parity tablosu, kullanım sıklığına göre öncelik, Luau ile yazılabilenler prelude'de |
| Render doğruluğu | Sahne/kamera sözleşmesi sabit; backend değiştirilebilir (yazılım → wgpu) |
| Fizik farkları | Ölçüm testleri + ayarlar veri dosyasında |
| Hukuki | Roblox varlık/shader kopyalamama; bağımsız proje beyanı |

## 8. Şu an (M0) doğrulanmış olanlar
`cargo test --workspace` geçer: reflection (942 sınıf, 652 enum, varsayılanlar), DOM (hiyerarşi, tip denetimi,
undo/redo, clone, Position↔CFrame), Luau (datatype'lar, Instance API, `task`, sinyaller, BindableEvent,
ModuleScript/`require`, `WaitForChild`, hata günlükleri), proje (kaydet/yükle gidiş-dönüş, şablonlar, exe paketleme),
editör oturumu (insert/undo/Play-Stop). `sentez run examples/hello-world/game.snplace` gerçek Luau ile çalışır.
**Dürüst durum**: Roblox API uyumu şimdilik ≈%1 (37/3186 fonksiyon) — çekirdek altyapı hazır, genişletme M1+.
Render şimdilik yazılım rasterizer (egui) — GPU yok. Fizik, karakter, GUI, ağ henüz yok.

## 9. Dağıtım ve Steam
`sentez-player` kendi sonuna eklenmiş yerleşik oyunu okur: `[exe][payload][len][SNPACK01]`. Windows/Linux/macOS
için hedef bazlı derleme (`cargo build --release -p sentez-player --target …`). Steam için `steam` cargo feature'ı ile
`steamworks-rs` opsiyonel bağlanır; Luau'ya Sentez Engine'a özgü `SteamService` (başarım, bulut, rich presence) açılır —
Roblox API'sinin dışında, isteğe bağlı bir eklenti olarak. Varlıklar M9'da sıkıştırılmış `.snpak` içine alınır.
