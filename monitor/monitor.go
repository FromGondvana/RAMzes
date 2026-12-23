package monitor

import (
	"context"
	"errors"
	"kos/hardware"
	"time"
)

const MiB = 1 << 20

var Pressure = errors.New("insufficient free memory or commit reserve")

func Limit(s hardware.Stats, reserve int) int {
	free := int(min(s.Available, s.CommitFree) / MiB)
	return max(0, min(free*60/100, free-max(1024, reserve)-256))
}
func Guard(ctx context.Context, cancel context.CancelCauseFunc, reserve int, read func() (hardware.Stats, error)) {
	t := time.NewTicker(250 * time.Millisecond)
	defer t.Stop()
	for {
		select {
		case <-ctx.Done():
			return
		case <-t.C:
			s, e := read()
			if e != nil {
				cancel(e)
				return
			}
			if min(s.Available, s.CommitFree) < uint64(reserve)*MiB {
				cancel(Pressure)
				return
			}
		}
	}
}
