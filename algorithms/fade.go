package algorithms

import "time"

var fade = Algorithm{"Bit Fade", func(w *Worker) error {
	for _, v := range []uint64{0, ^uint64(0)} {
		p := constant(v)
		if e := w.fill(p); e != nil {
			return e
		}
		if w.Waiting != nil {
			w.Waiting(w.Fade)
		}
		select {
		case <-w.Done():
			return w.Err()
		case <-time.After(w.Fade):
		}
		if e := w.verify(p); e != nil {
			return e
		}
	}
	return nil
}}
