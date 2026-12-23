package algorithms

var checker = Algorithm{"Checkerboard Pattern", func(w *Worker) error {
	for k := 0; k < 2; k++ {
		if e := w.round(func(i int) uint64 {
			if (i+k)%2 == 0 {
				return 0xaaaaaaaaaaaaaaaa
			}
			return 0x5555555555555555
		}); e != nil {
			return e
		}
	}
	return nil
}}
