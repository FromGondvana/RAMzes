package algorithms

import (
	"context"
	"sync/atomic"
	"time"
)

type Fault struct {
	Algorithm        string
	Pass, Offset     int
	Expected, Actual string
	At               time.Time
}
type Worker struct {
	context.Context
	Data       []uint64
	Base, Pass int // Base in words
	Fade       time.Duration
	Mismatch   func(index int, want, got uint64)
	Verified   func()
	Waiting    func(time.Duration)
	beforeRead func([]uint64)
}
type Algorithm struct {
	Name string
	Run  func(*Worker) error
}

var All = []Algorithm{address, checker, random, invert, move, modulo, ones, zeros, fade}

type pattern func(int) uint64

func constant(x uint64) pattern { return func(int) uint64 { return x } }
func mix(x uint64) uint64 {
	x += 0x9e3779b97f4a7c15
	x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9
	x = (x ^ (x >> 27)) * 0x94d049bb133111eb
	return x ^ (x >> 31)
}
func (w *Worker) check(i int, v uint64) {
	if got := atomic.LoadUint64(&w.Data[i]); got != v && w.Err() == nil {
		w.Mismatch(w.Base+i, v, got)
	}
}
func (w *Worker) inject() {
	if w.beforeRead != nil {
		w.beforeRead(w.Data)
	}
}
func (w *Worker) fill(p pattern) error {
	for i := range w.Data {
		if i%8192 == 0 && w.Err() != nil {
			return w.Err()
		}
		w.Data[i] = p(w.Base + i)
	}
	return nil
}
func (w *Worker) verify(p pattern) error {
	w.inject()
	for i := range w.Data {
		if i%8192 == 0 && w.Err() != nil {
			return w.Err()
		}
		w.check(i, p(w.Base+i))
	}
	if w.Verified != nil {
		w.Verified()
	}
	return w.Err()
}
func (w *Worker) round(p pattern) error {
	if e := w.fill(p); e != nil {
		return e
	}
	return w.verify(p)
}
func (w *Worker) walk(mask uint64) error {
	for b := 0; b < 64; b++ {
		if e := w.round(constant(mask ^ (1 << b))); e != nil {
			return e
		}
	}
	return nil
}
