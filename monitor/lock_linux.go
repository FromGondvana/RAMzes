package monitor

import (
	"fmt"
	"os"
	"syscall"
)

func Acquire() (func(), error) {
	f, e := os.OpenFile(fmt.Sprintf("/tmp/kos-memtest-%d.lock", os.Getuid()), os.O_CREATE|os.O_RDWR|syscall.O_NOFOLLOW, 0600)
	if e != nil {
		return nil, e
	}
	if e = syscall.Flock(int(f.Fd()), syscall.LOCK_EX|syscall.LOCK_NB); e != nil {
		f.Close()
		return nil, e
	}
	return func() { f.Close() }, nil
}
