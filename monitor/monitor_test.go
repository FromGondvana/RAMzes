package monitor

import (
	"context"
	"kos/hardware"
	"testing"
	"time"
)

func TestGuard(t *testing.T) {
	s := hardware.Stats{Available: 10000 * MiB, CommitFree: 5000 * MiB}
	if Limit(s, 1024) != 3000 || Limit(s, 4000) != 744 {
		t.Fatal("bad reserve")
	}
	ctx, cancel := context.WithCancelCause(context.Background())
	defer cancel(nil)
	go Guard(ctx, cancel, 1024, func() (hardware.Stats, error) {
		return hardware.Stats{Available: 2000 * MiB, CommitFree: 900 * MiB}, nil
	})
	select {
	case <-ctx.Done():
		if context.Cause(ctx) != Pressure {
			t.Fatal(context.Cause(ctx))
		}
	case <-time.After(2 * time.Second):
		t.Fatal("pressure ignored")
	}
}
