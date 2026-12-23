package engine

import (
	"context"
	"strings"
	"testing"
)

func TestSummary(t *testing.T) {
	for _, test := range []struct {
		status, mode string
		count        int
		fragment     string
	}{
		{"completed", "quick", 0, "No mismatches"}, {"completed", "benchmark", 0, "bandwidth"}, {"cancelled", "deep", 0, "stopped"}, {"failed", "custom", 0, "failed"}, {"cancelled", "custom", 4, "did not match"},
	} {
		r := Report{Status: test.status, Config: Config{Mode: test.mode}, Errors: test.count}
		s := r.Explain()
		if !strings.Contains(s.EN, test.fragment) || s.RU == "" {
			t.Fatal(s)
		}
	}
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	r := Run(ctx, Default(), nil)
	if r.Application == "" || r.Description != r.Explain() {
		t.Fatal(r)
	}
}
