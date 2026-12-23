package algorithms

var invert = Algorithm{"Moving Inversions", func(w *Worker) error {
	if e := w.fill(constant(0)); e != nil {
		return e
	}
	w.inject()
	for i := range w.Data {
		if i%8192 == 0 && w.Err() != nil {
			return w.Err()
		}
		w.check(i, 0)
		w.Data[i] = ^uint64(0)
	}
	for i := len(w.Data) - 1; i >= 0; i-- {
		if i%8192 == 0 && w.Err() != nil {
			return w.Err()
		}
		w.check(i, ^uint64(0))
		w.Data[i] = 0
	}
	return w.verify(constant(0))
}}
