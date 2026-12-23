package benchmark

import (
	"context"
	"slices"
	"sync"
	"sync/atomic"
	"time"
)

type Result struct {
	Operation string
	Threads   int
	GBs, NS   float64
	CacheRisk bool
}

var Ops = []string{"Read", "Write", "Copy", "Random", "Pointer chasing"}
var sink atomic.Uint64

func next(x uint64) uint64 { x ^= x << 13; x ^= x >> 7; return x ^ (x << 17) }

// Insert each new cache line at a pseudo-random point in one cycle.
func cycle(ctx context.Context, b []uint64) {
	b[0] = 0
	x := uint64(137)
	for i := 1; i < len(b)/8; i++ {
		if i%4096 == 0 && ctx.Err() != nil {
			return
		}
		x = next(x)
		j := 8 * (x % uint64(i))
		b[i*8] = b[j]
		b[j] = uint64(i * 8)
	}
}
func work(ctx context.Context, b []uint64, op string, block int) {
	var sum uint64
	x := uint64(431)
	n := len(b)
	if op == "Copy" {
		n /= 2
	}
	if op == "Pointer chasing" {
		n /= 8
	}
	for i := 0; i < n; i += block {
		if ctx.Err() != nil {
			return
		}
		end := min(n, i+block)
		switch op {
		case "Read":
			for _, v := range b[i:end] {
				sum += v
			}
		case "Write":
			for j := i; j < end; j++ {
				b[j] = uint64(j) ^ x
			}
		case "Copy":
			copy(b[n+i:], b[i:end])
		case "Random":
			for j := i; j < end; j++ {
				x = next(x)
				sum += b[x%uint64(n)]
			}
		case "Pointer chasing":
			for j := i; j < end; j++ {
				sum = b[sum%uint64(len(b))]
			}
		}
	}
	sink.Add(sum)
}
func parallel(data []uint64, n int, f func([]uint64)) time.Duration {
	var ready, done sync.WaitGroup
	ready.Add(n)
	done.Add(n)
	gate := make(chan struct{})
	for i := 0; i < n; i++ {
		go func() { defer done.Done(); ready.Done(); <-gate; f(data[i*len(data)/n : (i+1)*len(data)/n]) }()
	}
	ready.Wait()
	start := time.Now()
	close(gate)
	done.Wait()
	return time.Since(start)
}
func Run(ctx context.Context, data []uint64, threads, block, rounds int, cache uint64, update func(string, *Result)) error {
	for i := range data {
		if i%8192 == 0 && ctx.Err() != nil {
			return ctx.Err()
		}
		data[i] = uint64(i) + 1
	}
	counts := []int{1}
	if threads > 1 {
		counts = append(counts, threads)
	}
	for _, n := range counts {
		// Align partitions to full cache lines.
		buf := data[:len(data)/(8*n)*(8*n)]
		for _, op := range Ops {
			update(op, nil)
			if op == "Pointer chasing" {
				parallel(buf, n, func(b []uint64) { cycle(ctx, b) })
			}
			times := make([]float64, 0, rounds)
			for i := 0; i <= rounds; i++ {
				if ctx.Err() != nil {
					return ctx.Err()
				}
				d := parallel(buf, n, func(b []uint64) { work(ctx, b, op, block*128) })
				if ctx.Err() != nil {
					return ctx.Err()
				}
				if i > 0 {
					times = append(times, float64(d))
				}
			}
			slices.Sort(times)
			ns := times[len(times)/2]
			r := Result{Operation: op, Threads: n, CacheRisk: cache == 0 || uint64(len(buf)*8) < 4*cache}
			if op == "Pointer chasing" {
				r.NS = ns / float64(len(buf)/8/n)
			} else {
				r.GBs = float64(len(buf)*8) / ns
				if op == "Copy" {
					r.GBs /= 2
				}
			}
			update(op, &r)
		}
	}
	return nil
}
