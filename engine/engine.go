package engine

import (
	"context"
	"errors"
	"fmt"
	"kos/algorithms"
	"kos/allocator"
	"kos/benchmark"
	"kos/hardware"
	"kos/monitor"
	"kos/version"
	"runtime"
	"sync"
	"sync/atomic"
	"time"
)

type Config struct {
	Mode                                                         string
	MiB, Threads, Passes, FadeSeconds, Reserve, BlockKiB, Rounds int
	Continuous, Guided                                           bool
	Algorithms                                                   []string
}
type Report struct {
	Application                         string
	Description                         Summary
	Config                              Config
	Started                             time.Time
	Seconds, EstimatedTotal, WaitEndsAt float64
	Checks, ChecksTotal                 int64
	Status, Message, Current            string
	Pass, Done, Steps, Errors           int
	Faults                              []algorithms.Fault
	Results                             []benchmark.Result
	Memory                              hardware.Stats
}

func Threads() int { return max(1, min(32, runtime.GOMAXPROCS(0)-1)) }
func Default() Config {
	return Config{Mode: "quick", Threads: min(4, Threads()), Passes: 1, FadeSeconds: 60, Reserve: 1024, BlockKiB: 64, Rounds: 3}
}
func Names() []string {
	var names []string
	for _, a := range algorithms.All {
		names = append(names, a.Name)
	}
	return names
}
func prepare(c *Config, s hardware.Stats) ([]algorithms.Algorithm, error) {
	bad := errors.New("invalid test configuration")
	if c.Threads < 1 || c.Threads > Threads() || c.Reserve < 1024 || c.Reserve > 1048576 || c.MiB < 0 || c.FadeSeconds < 1 || c.FadeSeconds > 86400 {
		return nil, bad
	}
	limit := monitor.Limit(s, c.Reserve)
	if c.Guided {
		if c.Mode != "quick" && c.Mode != "standard" && c.Mode != "deep" {
			return nil, bad
		}
		c.MiB = PresetMiB(c.Mode, c.Reserve, s)
		c.Threads = Default().Threads
		c.Continuous = false
		c.FadeSeconds = 60
	} else if c.MiB == 0 {
		c.MiB = min(512, limit)
	}
	if c.MiB < 1 || c.MiB > limit {
		return nil, fmt.Errorf("%w (max %d MiB)", monitor.Pressure, limit)
	}
	names := Names()
	switch c.Mode {
	case "quick":
		c.Passes = 1
		c.Algorithms = names[:2]
	case "standard":
		c.Passes = 1
		c.Algorithms = names[:6]
	case "deep":
		c.Passes = 3
		c.Algorithms = names
	case "custom":
	case "benchmark":
		if c.BlockKiB < 1 || c.BlockKiB > 1024 || c.Rounds < 1 || c.Rounds > 15 || c.Rounds%2 == 0 || c.MiB < 16 || c.BlockKiB*2*c.Threads > 1024*c.MiB {
			return nil, bad
		}
		c.Continuous = false
		c.Passes = 1
		c.Algorithms = nil
		return nil, nil
	default:
		return nil, bad
	}
	if c.Passes < 1 || c.Passes > 10000 || len(c.Algorithms) == 0 || len(c.Algorithms) > len(names) {
		return nil, bad
	}
	var list []algorithms.Algorithm
	seen := map[string]bool{}
	for _, name := range c.Algorithms {
		for _, a := range algorithms.All {
			if name == a.Name && !seen[name] {
				list = append(list, a)
				seen[name] = true
			}
		}
	}
	if len(list) != len(c.Algorithms) {
		return nil, bad
	}
	return list, nil
}
func Run(parent context.Context, c Config, progress func(Report)) (r Report) {
	return run(parent, c, progress, allocator.Allocate)
}

func run(parent context.Context, c Config, progress func(Report), allocate func(int) ([]uint64, func() error, error)) (r Report) {
	r = Report{Started: time.Now(), Config: c, Status: "running"}
	var err error
	var checks atomic.Int64
	ctx, cancel := context.WithCancelCause(parent)
	defer func() { r.Description = r.Explain() }()
	defer func() {
		if cause := context.Cause(ctx); cause != nil {
			err = cause
		}
		cancel(nil)
		r.Checks = checks.Load()
		r.Application = version.Title
		r.Seconds = time.Since(r.Started).Seconds()
		r.Status = "completed"
		if r.Errors > 0 {
			r.Status = "errors"
		}
		if err != nil {
			r.Message = err.Error()
			r.Status = "failed"
			if errors.Is(err, context.Canceled) {
				r.Status = "cancelled"
			}
		}
	}()
	if parent.Err() != nil {
		return
	}
	release, err := monitor.Acquire()
	if err != nil {
		return
	}
	defer release()
	r.Memory, err = hardware.Memory()
	if err != nil {
		return
	}
	list, e := prepare(&c, r.Memory)
	r.Config = c
	if e != nil {
		err = e
		return
	}
	data, free, e := allocate(c.MiB * monitor.MiB)
	if e != nil {
		err = e
		return
	}
	defer func() {
		if e := free(); e != nil {
			err = e
		}
	}()
	stop, finish := context.WithCancel(ctx)
	joined := make(chan struct{})
	go func() { defer close(joined); monitor.Guard(stop, cancel, c.Reserve, hardware.Memory) }()
	defer func() { finish(); <-joined }()
	var mu sync.Mutex

	publish := func() {
		if progress != nil {
			mu.Lock()
			s := r
			s.Checks = checks.Load()
			s.Faults = nil
			s.Results = append([]benchmark.Result(nil), r.Results...)
			mu.Unlock()
			progress(s)
		}
	}
	if c.Mode == "benchmark" {
		r.Steps = len(benchmark.Ops)
		if c.Threads > 1 {
			r.Steps *= 2
		}
		err = benchmark.Run(ctx, data, c.Threads, c.BlockKiB, c.Rounds, r.Memory.Cache, func(name string, v *benchmark.Result) {
			r.Current = name
			if v != nil {
				r.Results = append(r.Results, *v)
				r.Done++
			}
			publish()
		})
		return
	}
	r.Steps = len(list) * c.Passes
	mismatch := func(i int, want, got uint64) {
		mu.Lock()
		defer mu.Unlock()
		r.Errors++
		r.Faults = append(r.Faults, algorithms.Fault{Algorithm: r.Current, Pass: r.Pass, Offset: i * 8, Expected: fmt.Sprintf("0x%016X", want), Actual: fmt.Sprintf("0x%016X", got), At: time.Now()})
		if r.Errors >= 1024 {
			cancel(errors.New("1024 fault safety limit"))
		}
	}
	for pass := 1; c.Continuous || pass <= c.Passes; pass++ {
		r.Pass = pass
		if c.Continuous {
			r.Done = 0
			r.Steps = len(list)
		}
		for _, a := range list {
			if ctx.Err() != nil {
				return
			}
			r.Current = a.Name
			r.WaitEndsAt = 0
			checks.Store(0)
			r.ChecksTotal = int64(rounds(a.Name) * c.Threads)
			publish()
			var wg sync.WaitGroup
			for i := 0; i < c.Threads; i++ {
				lo, hi := len(data)*i/c.Threads, len(data)*(i+1)/c.Threads
				wg.Add(1)
				go func() {
					defer wg.Done()
					if e := a.Run(&algorithms.Worker{Context: ctx, Base: lo, Data: data[lo:hi:hi], Pass: pass, Fade: time.Duration(c.FadeSeconds) * time.Second, Verified: func() { checks.Add(1) },
						Waiting: func(d time.Duration) {
							mu.Lock()
							r.WaitEndsAt = time.Since(r.Started).Seconds() + d.Seconds()
							mu.Unlock()
						}, Mismatch: mismatch}); e != nil {
						cancel(e)
					}
				}()
			}
			done := make(chan struct{})
			go func() { wg.Wait(); close(done) }()
			timer := time.NewTicker(400 * time.Millisecond)
		wait:
			for {
				select {
				case <-done:
					break wait
				case <-timer.C:
					publish()
				}
			}
			timer.Stop()
			if ctx.Err() != nil {
				return
			}
			r.Done++
			if r.Done%len(list) == 0 && !c.Continuous && pass < c.Passes {
				r.EstimatedTotal = time.Since(r.Started).Seconds() * float64(c.Passes) / float64(pass)
			}
			publish()
		}
	}
	return
}
