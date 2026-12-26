# Gnomo

Gnomo is a recipe app. The frontend is React and TypeScript, the API is Rust with Axum, and PostgreSQL stores recipe data. Redis supports the API, while S3-compatible RustFS stores recipe images.

## Local development

Requirements: Node.js, pnpm, Rust, and Docker Compose. Install workspace dependencies and start the local database, cache, and object storage:

```sh
pnpm install
docker compose up -d local_db local_redis local_rustfs init-rustfs
make db-migrate
```

Run the API and frontend in separate terminals:

```sh
make run-back
make run-front
```

Open <http://localhost:3030>. The API listens on <http://localhost:8085>; the frontend proxies `/api` requests to it. Local connection settings are in `back/.env`, `core/.env`, and `front/.env`.

## Project layout

- `front/` — React app and Vite configuration
- `back/` — Rust API and recipe endpoints
- `core/` — Prisma schema and database migrations
- `shared/contracts/` — API contract and generated types
- `shared/uikit/` — shared UI components
- `tooling/` — shared development config and Docker files

`make build-front` and `make build-back` build the respective applications. `make test-back` runs backend tests against the test database.
