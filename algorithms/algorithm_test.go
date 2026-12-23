package algorithms

import (
	"context"
	"testing"
	"time"
)

func TestPatterns(t *testing.T) {
	for _, a := range All {
		t.Run(a.Name, func(t *testing.T) {
			for _, bad := range []bool{false, true} {
				count := 0
				w := Worker{Context: context.Background(), Base: 103, Data: make([]uint64, 2051), Pass: 2, Fade: time.Millisecond,
					Mismatch: func(index int, want, got uint64) {
						count++
						if index != 113 || want^got != 1<<42 {
							t.Fatalf("incorrect fault at %d: %x %x", index, want, got)
						}
					}}
				if bad {
					w.beforeRead = func(b []uint64) { b[10] ^= 1 << 42; w.beforeRead = nil }
				}
				if e := a.Run(&w); e != nil {
					t.Fatal(e)
				}
				if bad && count != 1 || !bad && count != 0 {
					t.Fatal("mismatches", count)
				}
				ctx, cancel := context.WithCancel(w.Context)
				cancel()
				w.Context = ctx
				if a.Run(&w) != context.Canceled {
					t.Fatal("ignored cancellation")
				}
			}
		})
	}
}
