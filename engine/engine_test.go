package engine

import (
	"context"
	"errors"
	"kos/algorithms"
	"kos/allocator"
	"kos/hardware"
	"runtime"
	"testing"
	"time"
)

func TestConfig(t *testing.T) {
	c := Default()
	s := hardware.Stats{Available: 8 << 30, CommitFree: 8 << 30}
	for _, mode := range []string{"quick", "standard", "deep"} {
		c.Mode = mode
		l, e := prepare(&c, s)
		if e != nil || len(l) != map[string]int{"quick": 2, "standard": 6, "deep": 9}[mode] {
			t.Fatal(mode, e)
		}
	}
	c.Mode = "custom"
	c.Algorithms = []string{"invalid"}
	if _, e := prepare(&c, s); e == nil {
		t.Fatal("invalid algorithm")
	}
	c.Mode = "quick"
	c.MiB = 5000
	if _, e := prepare(&c, s); e == nil {
		t.Fatal("unsafe size")
	}
}
func TestWorkers(t *testing.T) {
	c := Default()
	c.MiB = 1
	c.Mode = "custom"
	c.Passes = 2
	c.Algorithms = []string{"injected"}
	old := algorithms.All
	defer func() { algorithms.All = old }()
	algorithms.All = append(old, algorithms.Algorithm{Name: "injected", Run: func(w *algorithms.Worker) error { w.Mismatch(w.Base, 0, 1); return nil }})
	r := Run(context.Background(), c, nil)
	if r.Status != "errors" || r.Errors != c.Threads*2 {
		t.Fatal(r)
	}
	seen := map[[2]int]bool{}
	for _, f := range r.Faults {
		seen[[2]int{f.Pass, f.Offset}] = true
		if f.Algorithm != "injected" || f.At.Before(r.Started) || f.Actual != "0x0000000000000001" {
			t.Fatal(f)
		}
	}
	for i := 0; i < c.Threads; i++ {
		if !seen[[2]int{2, (131072 * i / c.Threads) * 8}] {
			t.Fatal(seen)
		}
	}
}
func TestCleanup(t *testing.T) {
	before := runtime.NumGoroutine()
	c := Default()
	c.MiB = 1
	live := 0
	alloc := func(n int) ([]uint64, func() error, error) {
		b, release, e := allocator.Allocate(n)
		if e != nil {
			t.Fatal(e)
		}
		live++
		return b, func() error { live--; return release() }, nil
	}
	for i := 0; i < 20; i++ {
		c.Continuous = i%2 == 1
		ctx, cancel := context.WithCancel(context.Background())
		r := run(ctx, c, func(p Report) {
			if c.Continuous && p.Pass == 2 {
				cancel()
			}
		}, alloc)
		cancel()
		if live != 0 || r.Errors != 0 || c.Continuous && r.Status != "cancelled" || !c.Continuous && r.Status != "completed" {
			t.Fatal(r, live)
		}
	}
	c.Mode = "custom"
	c.Algorithms = []string{"Bit Fade"}
	ctx, cancel := context.WithTimeout(context.Background(), 100*time.Millisecond)
	defer cancel()
	r := run(ctx, c, nil, alloc)
	if r.Seconds > 2 || r.Message != context.DeadlineExceeded.Error() || live != 0 {
		t.Fatal(r)
	}
	time.Sleep(30 * time.Millisecond)
	if runtime.NumGoroutine() > before {
		t.Fatal("goroutine leak")
	}
	r = run(context.Background(), c, nil, func(int) ([]uint64, func() error, error) { return nil, nil, errors.New("allocation failure") })
	if r.Status != "failed" || r.Message != "allocation failure" {
		t.Fatal(r)
	}
}
func TestGuided(t *testing.T) {
	for _, name := range []string{"quick", "standard", "deep"} {
		c := Default()
		c.Mode = name
		c.Guided = true
		c.Continuous = true
		s := hardware.Stats{Available: 8 << 30, CommitFree: 8 << 30}
		l, e := prepare(&c, s)
		if e != nil || c.Continuous || c.MiB != map[string]int{"quick": 512, "standard": 4096, "deep": 4096}[name] {
			t.Fatal(c, e)
		}
		for _, a := range l {
			checks := 0
			e = a.Run(&algorithms.Worker{Context: context.Background(), Data: make([]uint64, 129), Verified: func() { checks++ }, Mismatch: func(int, uint64, uint64) { t.Fatal(a.Name) }})
			if e != nil || checks != rounds(a.Name) {
				t.Fatal(a.Name, e, checks)
			}
		}
		s.CommitFree = 1200 << 20
		if _, e = prepare(&c, s); e == nil {
			t.Fatal("reserve bypassed")
		}
	}
}

func TestPauseProgress(t *testing.T) {
	c := Default()
	c.Mode = "custom"
	c.MiB = 1
	c.Algorithms = []string{"Bit Fade"}
	c.FadeSeconds = 4
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
	defer cancel()
	sawPause := false
	r := Run(ctx, c, func(p Report) {
		if p.WaitEndsAt >= 4 && p.ChecksTotal == int64(2*c.Threads) {
			sawPause = true
			cancel()
		}
	})
	if !sawPause || r.Status != "cancelled" {
		t.Fatal(r)
	}
}
