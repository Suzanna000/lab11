package main

import (
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
)

func sharedPath() string {
	dir := os.Getenv("DATA_DIR")
	if dir == "" {
		dir = "/data"
	}
	return filepath.Join(dir, "exchange.txt")
}

func main() {
	port := os.Getenv("PORT")
	if port == "" {
		port = "8080"
	}
	dataDir := os.Getenv("DATA_DIR")
	if dataDir == "" {
		dataDir = "/data"
	}
	_ = os.MkdirAll(dataDir, 0o755)

	http.HandleFunc("/health", func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte("ok"))
	})
	http.HandleFunc("/data", func(w http.ResponseWriter, _ *http.Request) {
		p := sharedPath()
		b, err := os.ReadFile(p)
		if err != nil {
			if os.IsNotExist(err) {
				b = []byte("(empty)")
			} else {
				b = []byte("(read error)")
			}
		}
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write(b)
	})
	http.HandleFunc("/write", func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost {
			http.Error(w, "method not allowed", http.StatusMethodNotAllowed)
			return
		}
		body, _ := io.ReadAll(r.Body)
		_ = r.Body.Close()
		dir := os.Getenv("DATA_DIR")
		if dir == "" {
			dir = "/data"
		}
		_ = os.MkdirAll(dir, 0o755)
		f, err := os.OpenFile(filepath.Join(dir, "exchange.txt"), os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
		if err != nil {
			http.Error(w, "write error", http.StatusInternalServerError)
			return
		}
		_, _ = fmt.Fprintf(f, "[go] %s\n", string(body))
		_ = f.Close()
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte("written"))
	})
	http.HandleFunc("/", func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write([]byte("go — /health, /data, POST /write"))
	})

	addr := ":" + port
	_ = http.ListenAndServe(addr, nil)
}
