# Слои: базовый образ → зависимости (кэш) → код в конце
FROM python:3.12-slim AS base
ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PIP_NO_CACHE_DIR=1 \
    DATA_DIR=/data \
    SERVICE_NAME=python

WORKDIR /app

# Зависимости отдельно (requirements пустой — слой стабилен при добавлении пакетов)
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

COPY app.py .

EXPOSE 5000
CMD ["python", "app.py"]
