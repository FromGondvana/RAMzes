package reports

import (
	"bytes"
	"encoding/csv"
	"kos/algorithms"
	"kos/benchmark"
	"kos/engine"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func TestArchivedGuidance(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("APPDATA", dir)
	t.Setenv("XDG_CONFIG_HOME", dir)
	r := engine.Report{Started: time.Now(), Config: engine.Config{Mode: "custom", Algorithms: []string{"Bit Fade"}, MiB: 32}, Steps: 1, Status: "cancelled", Errors: 1,
		Description: engine.Summary{RU: "старое пояснение", EN: "previous text"},
		Faults:      []algorithms.Fault{{Algorithm: "Bit Fade", Pass: 1, Offset: 48, Expected: "0xFFFFFFFFFFFFFFFF", Actual: "0xFFFFFFFFFFFFFFFE"}}}
	if err := Save(r); err != nil {
		t.Fatal(err)
	}
	ids, err := List()
	if err != nil || len(ids) != 1 {
		t.Fatal(ids, err)
	}
	d, err := Dir()
	if err != nil {
		t.Fatal(err)
	}
	path := filepath.Join(d, ids[0])
	before, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	loaded, err := Load(ids[0])
	if err != nil || loaded.Description != r.Explain() {
		t.Fatal(loaded, err)
	}
	b, err := CSV(loaded)
	if err != nil {
		t.Fatal(err)
	}
	rows, err := csv.NewReader(bytes.NewReader(b)).ReadAll()
	if err != nil || len(rows) != 3 || len(rows[1]) != 19 || rows[1][17] != loaded.Description.RU || rows[1][18] != loaded.Description.EN {
		t.Fatal(rows, err)
	}
	for _, lang := range []string{"ru", "en"} {
		txt := string(Text(loaded, lang))
		s := loaded.Description.RU
		if lang == "en" {
			s = loaded.Description.EN
		}
		if !strings.Contains(txt, s) || !strings.Contains(txt, "0xFFFFFFFFFFFFFFFF → 0xFFFFFFFFFFFFFFFE") || !strings.Contains(txt, "Bit Fade") {
			t.Fatal(txt)
		}
	}
	after, err := os.ReadFile(path)
	if err != nil || !bytes.Equal(before, after) {
		t.Fatal("archive changed", err)
	}
}

func TestTextBenchmark(t *testing.T) {
	r := engine.Report{Status: "completed", Config: engine.Config{Mode: "benchmark"}, Results: []benchmark.Result{
		{Operation: "Read", Threads: 1, GBs: 1.25, CacheRisk: true},
		{Operation: "Pointer chasing", Threads: 1, NS: 25.5},
	}}
	for _, test := range []struct{ lang, rate, delay, warning, excluded string }{
		{"ru", "ГБ/с", "нс", "Кеш", "Ошибки данных"},
		{"en", "GB/s", "ns", "cache", "Mismatches"},
	} {
		s := string(Text(r, test.lang))
		if !strings.Contains(s, test.rate) || !strings.Contains(s, test.delay) || !strings.Contains(s, test.warning) || strings.Contains(s, test.excluded) {
			t.Fatal(s)
		}
	}
}
