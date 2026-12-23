package hardware

type Stats struct{ Total, Available, CommitFree, Cache uint64 }
type Module struct {
	Slot, Manufacturer, Model, Serial, Type string
	Capacity, Rated, Configured             uint64
}
