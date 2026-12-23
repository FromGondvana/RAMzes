package algorithms

var address = Algorithm{"Address Pattern", func(w *Worker) error { return w.round(func(i int) uint64 { return uint64(i * 8) }) }}
