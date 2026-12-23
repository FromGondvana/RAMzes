package reports

import (
	"bytes"
	"encoding/csv"
	"encoding/json"
	"errors"
	"fmt"
	"kos/engine"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"time"
)

func Dir() (string, error) {
	d, e := os.UserConfigDir()
	if e != nil {
		return "", e
	}
	d = filepath.Join(d, "KOS MemTest", "history")
	return d, os.MkdirAll(d, 0700)
}
func Save(r engine.Report) error {
	d, e := Dir()
	if e != nil {
		return e
	}
	f, e := os.CreateTemp(d, "run-*")
	if e != nil {
		return e
	}
	defer os.Remove(f.Name())
	e = json.NewEncoder(f).Encode(r)
	if closeErr := f.Close(); e == nil {
		e = closeErr
	}
	if e != nil {
		return e
	}
	return os.Rename(f.Name(), filepath.Join(d, fmt.Sprintf("%019d.json", r.Started.UnixNano())))
}
func List() ([]string, error) {
	d, e := Dir()
	if e != nil {
		return nil, e
	}
	files, e := os.ReadDir(d)
	if e != nil {
		return nil, e
	}
	names := []string{}
	for _, f := range files {
		if strings.HasSuffix(f.Name(), ".json") {
			names = append(names, f.Name())
		}
	}
	slices.Reverse(names)
	return names, nil
}
func Load(id string) (engine.Report, error) {
	var r engine.Report
	if filepath.Base(id) != id || !strings.HasSuffix(id, ".json") || !filepath.IsLocal(id) {
		return r, errors.New("invalid id")
	}
	d, e := Dir()
	if e != nil {
		return r, e
	}
	b, e := os.ReadFile(filepath.Join(d, id))
	if e != nil {
		return r, e
	}
	e = json.Unmarshal(b, &r)
	// Use current guidance for known outcomes without rewriting archived files.
	if s := r.Explain(); s != (engine.Summary{}) {
		r.Description = s
	}
	return r, e
}
func CSV(r engine.Report) ([]byte, error) {
	var b bytes.Buffer
	w := csv.NewWriter(&b)
	w.Write(strings.Fields("start mode status seconds MiB errors operation threads GB/s ns cacheRisk pass offsetBytes expected actual detected application descriptionRU descriptionEN"))
	row := func(op string, n int, v ...any) {
		fields := []string{r.Started.Format(time.RFC3339Nano), r.Config.Mode, r.Status, fmt.Sprint(r.Seconds), fmt.Sprint(r.Config.MiB), fmt.Sprint(r.Errors), op, fmt.Sprint(n)}
		for _, x := range v {
			fields = append(fields, fmt.Sprint(x))
		}
		for len(fields) < 16 {
			fields = append(fields, "")
		}
		fields = append(fields, r.Application, r.Description.RU, r.Description.EN)
		for i, s := range fields {
			if strings.ContainsAny(first(s), "=+-@\t\r\n") {
				fields[i] = "'" + s
			}
		}
		w.Write(fields)
	}
	row("", r.Config.Threads)
	for _, x := range r.Results {
		row(x.Operation, x.Threads, x.GBs, x.NS, x.CacheRisk)
	}
	for _, x := range r.Faults {
		row(x.Algorithm, r.Config.Threads, "", "", "", x.Pass, x.Offset, x.Expected, x.Actual, x.At.Format(time.RFC3339Nano))
	}
	w.Flush()
	return b.Bytes(), w.Error()
}
func first(s string) string { return s[:min(1, len(s))] }
