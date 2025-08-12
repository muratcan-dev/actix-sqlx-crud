# Rust + Actix Web + SQLx — Minimal CRUD API (UUIDv7)

Bu projede **Actix Web** ve **SQLx** kullanarak **çok basit** bir CRUD API kuruyoruz.  
Amaç: rotaları bağlama, handler yazma, SQLx ile Postgres’e bağlanma, migration yönetimi ve **UUIDv7** kullanımı.

> Not: ID’ler uygulamada `Uuid::now_v7()` ile üretilir; veritabanında ek eklenti gerektirmez.

---

## Amaç
- Tek tablo: `items (id UUID, name TEXT)`
- Rotalar: **POST /items**, **GET /items**, **PUT /items/{id}**, **DELETE /items/{id}**
- `.env` ile `HOST`, `PORT`, `DATABASE_URL` yönetimi
- Kodun **minimal** ve anlaşılır olması

---

## Önkoşullar
- Rust (güncel stable toolchain, edition = 2024)
- PostgreSQL (lokalde kurulu)
- `sqlx-cli` (veritabanı ve migration komutları için)
- `~/.cargo/bin` PATH’te (Windows)

---

## Bağımlılıklar (`Cargo.toml`)
```toml
[package]
name = "actix-sqlx-crud"
version = "0.1.0"
edition = "2024"

[dependencies]
actix-web = "4.9.0"
tokio = { version = "1.40", features = ["macros", "rt-multi-thread"] }
dotenvy = "0.15"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
sqlx = { version = "0.8", default-features = false, features = ["postgres", "runtime-tokio-rustls", "macros", "uuid"] }
uuid = { version = "1", features = ["serde", "v7"] }
```

---

## .env
Proje kökünde `.env.example` dosyasını `.env` olarak kopyala ve gerekirse düzenle:
```env
HOST=127.0.0.1
PORT=8080
DATABASE_URL=postgres://postgres:rootroot@localhost:5432/actix_crud
```

---

## sqlx-cli kurulumu ve veritabanı
```bash
cargo install sqlx-cli --no-default-features --features rustls,postgres

# .env içindeki DATABASE_URL'e göre DB oluşturur
sqlx database create

# migration oluştur
sqlx migrate add create_items
```
`migrations/*_create_items.sql` içeriği (ID’yi uygulama üretecek):
```sql
CREATE TABLE IF NOT EXISTS items (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL
);
```
Migration çalıştır:
```bash
sqlx migrate run
```

---

## Çalıştırma
```bash
cargo run
```

### Test (cURL)
```bash
# CREATE
curl -X POST http://127.0.0.1:8080/items      -H "Content-Type: application/json"      -d '{"name": "Kalem"}'

# LIST
curl http://127.0.0.1:8080/items

# UPDATE
curl -X PUT http://127.0.0.1:8080/items/<UUID>      -H "Content-Type: application/json"      -d '{"name": "Defter"}'

# DELETE
curl -X DELETE http://127.0.0.1:8080/items/<UUID>
```

---

## Proje yapısı (öneri)
```
.
├─ .env
├─ migrations/
│  └─ 2025xxxxxx_create_items.sql
├─ Cargo.toml
└─ src/
   └─ main.rs
```

---

## Sorun giderme
- **`sqlx: command not found`** → `~/.cargo/bin` PATH’e eklendi mi?
- **Bağlantı hatası** → `DATABASE_URL` ve Postgres servisinin çalıştığını kontrol edin.
- **OpenSSL hataları** → `sqlx-cli` kurulumu `--features rustls,postgres` ile yapıldı mı?

---

## Lisans
MIT
