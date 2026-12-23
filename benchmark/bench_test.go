package benchmark

import (
	"context"
	"testing"
)

func TestCycle(t *testing.T) {
	b := make([]uint64, 8*1001)
	cycle(context.Background(), b)
	i := uint64(0)
	for j := 1; j <= 1001; j++ {
		i = b[i]
		if (i == 0) != (j == 1001) {
			t.Fatal(j)
		}
	}
	n := 0
	e := Run(context.Background(), b, 2, 1, 3, 0, func(_ string, r *Result) {
		if r != nil {
			n++
			if !r.CacheRisk || r.GBs+r.NS <= 0 {
				t.Fatal(r)
			}
		}
	})
	if e != nil || n != 10 {
		t.Fatal(e, n)
	}
}
