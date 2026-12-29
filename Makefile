-include back/.env

DATABASE_URL ?= postgres://test:test@localhost:5434/test
TEST_DATABASE_URL ?= postgres://gnomo:gnomo@localhost:5435/gnome_test_db

# CORE 


.PHONY: db-emit-contract
db-emit-contract:
	cd core && \
	pnpm prisma contract emit

.PHONY: db-update
db-update:
	cd core && \
	pnpm prisma db update --to db

.PHONY: db-migrate
db-migrate: db-update
	cd core && \
	pnpm prisma db migrate --to db

.PHONY: db-test-migrate
db-test-migrate: 
	cd core && \
	DATABASE_URL=${TEST_DATABASE_URL} pnpm prisma db migrate --to db

.PHONY: db-migration-plan
db-migration-plan:
	cd core && \
	pnpm prisma migration plan --name $(name)

.PHONY: db-migration-new
db-migration-new:
	cd core && \
	pnpm prisma migration new --name $(name) --from $(from)


# SHARED

.PHONY: build-uikit
build-uikit:
	cd shared/uikit && \
	pnpm build

.PHONY: build-shared
build-shared: build-uikit

.PHONY: build-contracts
build-contracts:
	cd shared/contracts && \
	pnpm create-main && \
	pnpm exec tsp compile .

.PHONY: generate-front-contracts
generate-front-contracts: build-contracts
	cd shared/contracts && \
	./generate-front-types.sh && \
	cd ../../ && \
	pnpm prettier --write front/src/generated/contracts/*.ts

.PHONY: generate-back-contracts
generate-back-contracts: build-contracts
	cd shared/contracts && \
	./generate-back-types.sh

.PHONY: generate-contracts
generate-contracts: generate-back-contracts generate-front-contracts

# BACK

.PHONY: generate-models
generate-models:
	cd back && \
	sqlx-gen generate entities \
	--type-overrides "numeric=bigdecimal::BigDecimal" \
	--database-url "${DATABASE_URL}" \
	-o ./src/domain/models \
	-s kitchen

.PHONY: run-back
run-back: generate-back-contracts
	cd back && \
	cargo watch -w src --no-gitignore -w .env -x check -x run

.PHONY: build-back
build-back: 
	cd back && \
	cargo build $(ARGS)

.PHONY: test-back
test-back: db-test-migrate
	cd back && \
	DATABASE_URL=${TEST_DATABASE_URL} cargo test

.PHONY: docker-back
docker-back: test-back
	docker compose up db -d && \
	docker compose up -d --no-deps --build back

# FRONT

.PHONY: run-front
run-front:
	cd front && \
	pnpm vite --host

.PHONY: build-front
build-front: build-uikit generate-front-contracts
	cd front && \
	pnpm build

.PHONY: lint-front
lint-front: ## Check for lint errors
	cd front && pnpm eslint .

.PHONY: docker-front
docker-front: 
	docker compose up -d --no-deps --build front

# DOCKER

.PHONY: docker-release
docker-release: docker-back docker-front