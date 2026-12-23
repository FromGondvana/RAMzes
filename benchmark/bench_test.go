package benchmark

import (
	"context"
	"math"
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
	// Time the minimum supported buffer. The small cycle above can finish
	// within a single Windows clock tick.
	buf := make([]uint64, 16<<20/8)
	e := Run(context.Background(), buf, 2, 1, 3, 0, func(_ string, r *Result) {
		if r != nil {
			n++
			value := r.GBs + r.NS
			if !r.CacheRisk || value <= 0 || math.IsInf(value, 0) || math.IsNaN(value) {
				t.Fatal(r)
			}
		}
	})
	if e != nil || n != 10 {
		t.Fatal(e, n)
	}
}
