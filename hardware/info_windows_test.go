package hardware

import (
	"context"
	"testing"
	"time"
)

func TestMemoryWindows(t *testing.T) {
	s, e := Memory()
	if e != nil || s.Total == 0 || s.Available > s.Total {
		t.Fatal(s, e)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	m, e := Modules(ctx)
	if e != nil {
		t.Log("CIM unavailable", e)
		return
	}
	t.Log("CIM module count", len(m))
}
