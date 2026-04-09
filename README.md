# Лабораторная работа №11 — контейнеризация (мультиязычные сервисы)

| Поле | Значение |
|------|----------|
| **ФИО** | Буниатян Сюзанна Смбатовна |
| **Группа** | 221131 |
| **Вариант** | 3 |
| **Номер лабораторной** | 11 |

## Выполненные пункты (вариант 3)

**Средняя сложность:** 3, 5, 7  

- **3** — многоэтапный `Dockerfile` для Rust (`rust-app/Dockerfile`).
- **5** — `docker-compose.yml` поднимает сервисы Python, Go и Rust.
- **7** — именованный volume `shared_data`, смонтированный в `/data` во всех трёх контейнерах (общий файл `exchange.txt`).

Дополнительно для полноты стека: пользовательская сеть `appnet`, `healthcheck` для каждого сервиса, лимиты CPU/памяти (`deploy.resources`), переменные окружения (`PORT`, `DATA_DIR`, `SERVICE_NAME`).

**Повышенная сложность:** 3, 5  

- **3** — GitHub Actions (`.github/workflows/docker-publish.yml`): сборка и публикация образов в GHCR для всех трёх языков.
- **5** — порядок слоёв в Dockerfiles: сначала манифесты зависимостей и установка, исходный код копируется позже; `.dockerignore`; в CI — кэш Buildx (`type=gha`). Для Go — отдельный слой `go mod` / копирование `main.go`; для Rust — фиктивный `main` для прогрева кэша зависимостей; для Python — `requirements.txt` до `app.py`.

**Buildx (arm64/amd64):** задаётся в workflow через `platforms: linux/amd64,linux/arm64`.

## Запуск локально

```bash
docker compose up --build
```

### Автоматическая проверка работоспособности

Из корня репозитория (нужны Docker и `curl`):

```bash
bash scripts/verify.sh
```

Скрипт собирает образы, поднимает compose, проверяет HTTP 200 на `/health` у всех трёх сервисов и обмен через volume (POST в Python, чтение через Go), затем выполняет `docker compose down`.

Порты по умолчанию: Python `5000`, Go `8080`, Rust `3000`. Переопределение: переменные `PYTHON_PORT`, `GO_PORT`, `RUST_PORT`.

Проверка общего volume:

```bash
curl -s http://localhost:5000/data
curl -d "hello" -X POST http://localhost:8080/write
curl -s http://localhost:3000/data
```

## Сравнение размеров образов

```bash
docker compose build
docker images | grep -E 'api-python|api-go|api-rust|lab11|python-app|go-app|rust-app'
```

(имена тегов зависят от префикса проекта compose; смотрите вывод `docker images` после сборки.)

## CI/CD (GHCR)

При пуше в ветки `main` или `master` workflow собирает и пушит образы:

`ghcr.io/<владелец>/<репозиторий>-python`  
`ghcr.io/<владелец>/<репозиторий>-go`  
`ghcr.io/<владелец>/<репозиторий>-rust`  

Для пакетов в настройках репозитория GitHub может потребоваться разрешить видимость пакетов.

## Структура репозитория

- `python-app/` — Python (stdlib HTTP), Dockerfile с разделением слоёв зависимостей.
- `go-app/` — Go, многоэтапная сборка, финальный образ Alpine (статический бинарник + `wget` для healthcheck).
- `rust-app/` — Rust, многоэтапная сборка, финальный `debian:bookworm-slim`.
- `docker-compose.yml` — оркестрация трёх сервисов.
