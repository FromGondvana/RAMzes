package algorithms

var modulo = Algorithm{"Modulo Pattern", func(w *Worker) error {
	for k := 0; k < 20; k++ {
		for i := k; i < len(w.Data); i += 20 {
			if i%8192 < 20 && w.Err() != nil {
				return w.Err()
			}
			w.Data[i] = ^uint64(0)
		}
		for i := range w.Data {
			if i%8192 == 0 && w.Err() != nil {
				return w.Err()
			}
			if i%20 != k {
				w.Data[i] = 0
			}
		}
		if e := w.verify(func(i int) uint64 {
			if (i-w.Base)%20 == k {
				return ^uint64(0)
			}
			return 0
		}); e != nil {
			return e
		}
	}
	return nil
}}
