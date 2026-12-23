package algorithms

var zeros = Algorithm{"Walking Zeros", func(w *Worker) error { return w.walk(^uint64(0)) }}
