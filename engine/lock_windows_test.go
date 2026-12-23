package engine

import (
	"kos/monitor"
	"testing"
)

func TestLock(t *testing.T) {
	release, e := monitor.Acquire()
	if e != nil {
		t.Fatal(e)
	}
	defer release()
	if second, e := monitor.Acquire(); e == nil {
		second()
		t.Fatal("concurrent allocation allowed")
	}
}
