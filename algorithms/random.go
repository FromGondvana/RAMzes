package algorithms

var random = Algorithm{"Random Data Pattern", func(w *Worker) error {
	return w.round(func(i int) uint64 { return mix(uint64(i) ^ uint64(w.Pass)<<40) })
}}
