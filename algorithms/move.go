package algorithms

var move = Algorithm{"Block Move", func(w *Worker) error {
	p := func(i int) uint64 { return mix(uint64(i)) }
	if e := w.fill(p); e != nil {
		return e
	}
	n := len(w.Data) / 2
	for i := 0; i < n; i += 512 {
		if w.Err() != nil {
			return w.Err()
		}
		copy(w.Data[n+i:], w.Data[i:min(i+512, n)])
	}
	return w.verify(func(i int) uint64 {
		if i-w.Base >= n && i-w.Base < 2*n {
			i -= n
		}
		return p(i)
	})
}}
