package main

import (
	"context"
	"encoding/json"
	"flag"
	"fmt"
	"kos/engine"
	"kos/hardware"
	"kos/reports"
	"kos/version"
	"os"
	"os/signal"
	"strings"
	"time"
)

func main() { os.Exit(run()) }
func run() int {
	c := engine.Default()
	showVersion := flag.Bool("version", false, "print RAMzes Tool version and exit")
	flag.StringVar(&c.Mode, "mode", c.Mode, "quick, standard, deep, custom, benchmark or info")
	flag.IntVar(&c.MiB, "mib", 0, "buffer MiB (0 = automatic)")
	flag.IntVar(&c.Threads, "threads", c.Threads, "workers")
	flag.IntVar(&c.Passes, "passes", 1, "custom passes")
	flag.IntVar(&c.FadeSeconds, "fade", 60, "Bit Fade seconds per pattern")
	flag.IntVar(&c.BlockKiB, "block", 64, "benchmark chunk KiB")
	flag.IntVar(&c.Rounds, "rounds", 3, "odd benchmark sample count")
	flag.IntVar(&c.Reserve, "reserve", 1024, "minimum available MiB")
	flag.BoolVar(&c.Continuous, "continuous", false, "repeat until interrupted")
	names := flag.String("algorithms", "", "comma separated: "+strings.Join(engine.Names(), ", "))
	csv := flag.String("csv", "", "new CSV file")
	flag.Parse()
	if *showVersion {
		fmt.Println(version.Title)
		return 0
	}
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	out := json.NewEncoder(os.Stdout)
	fail := func(e error) int { fmt.Fprintln(os.Stderr, e); return 2 }
	if c.Mode == "info" {
		ctx, cancel := context.WithTimeout(ctx, 15*time.Second)
		defer cancel()
		s, e := hardware.Memory()
		if e != nil {
			return fail(e)
		}
		m, e := hardware.Modules(ctx)
		if e != nil {
			fmt.Fprintln(os.Stderr, e)
		}
		if e := out.Encode(map[string]any{"memory": s, "modules": m}); e != nil {
			return fail(e)
		}
		return 0
	}
	if *names != "" {
		for _, v := range strings.Split(*names, ",") {
			c.Algorithms = append(c.Algorithms, strings.TrimSpace(v))
		}
	}
	last := ""
	r := engine.Run(ctx, c, func(p engine.Report) {
		if last != p.Current {
			fmt.Fprintln(os.Stderr, p.Pass, p.Current)
			last = p.Current
		}
	})
	if e := out.Encode(r); e != nil {
		return fail(e)
	}
	if e := reports.Save(r); e != nil {
		return fail(e)
	}
	if *csv != "" {
		b, e := reports.CSV(r)
		if e != nil {
			return fail(e)
		}
		f, e := os.OpenFile(*csv, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0600)
		if e != nil {
			return fail(e)
		}
		_, e = f.Write(b)
		ec := f.Close()
		if e != nil {
			return fail(e)
		}
		if ec != nil {
			return fail(ec)
		}
	}
	if r.Errors > 0 {
		return 1
	}
	if r.Status == "cancelled" {
		return 130
	}
	if r.Status != "completed" {
		return 2
	}
	return 0
}
