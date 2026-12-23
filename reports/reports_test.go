package reports

import (
	"bytes"
	"encoding/csv"
	"kos/algorithms"
	"kos/engine"
	"testing"
	"time"
)

func TestSave(t *testing.T) {
	d := t.TempDir()
	t.Setenv("APPDATA", d)
	t.Setenv("XDG_CONFIG_HOME", d)
	r := engine.Report{Started: time.Now(), Faults: []algorithms.Fault{{Offset: 48, Expected: "0xFFFFFFFFFFFFFFFF"}}}
	if e := Save(r); e != nil {
		t.Fatal(e)
	}
	l, e := List()
	if e != nil || len(l) != 1 {
		t.Fatal(e)
	}
	x, e := Load(l[0])
	if e != nil || x.Faults[0].Offset != 48 {
		t.Fatal(e)
	}
	b, e := CSV(x)
	if e != nil {
		t.Fatal(e)
	}
	rows, e := csv.NewReader(bytes.NewReader(b)).ReadAll()
	if e != nil || rows[2][13] != r.Faults[0].Expected {
		t.Fatal(e)
	}
}
