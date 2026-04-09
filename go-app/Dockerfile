# Многоэтапная сборка: кэш модулей отдельно от исходников
FROM golang:1.22 AS builder
WORKDIR /app

COPY go.mod ./
COPY main.go .
RUN CGO_ENABLED=0 GOOS=linux go build -ldflags="-s -w" -o /server .

# Alpine вместо scratch — нужен wget для healthcheck в compose (бинарь статический)
FROM alpine:3.19
RUN apk add --no-cache ca-certificates wget
COPY --from=builder /server /server
ENV DATA_DIR=/data \
    PORT=8080
EXPOSE 8080
ENTRYPOINT ["/server"]
