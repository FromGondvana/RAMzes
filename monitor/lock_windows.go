package monitor

import (
	"errors"
	"golang.org/x/sys/windows"
)

// Keep the named object alive until all pages have been released.
// Ownership would tie a Go goroutine to one OS thread.
func Acquire() (func(), error) {
	name, err := windows.UTF16PtrFromString(`Local\KOS.MemTest.Buffer.v1`)
	if err != nil {
		return nil, err
	}
	h, err := windows.CreateMutex(nil, false, name)
	if err != nil {
		if h != 0 {
			windows.CloseHandle(h)
		}
		if errors.Is(err, windows.ERROR_ALREADY_EXISTS) {
			return nil, errors.New("another RAMzes Tool run is active")
		}
		return nil, err
	}
	return func() { windows.CloseHandle(h) }, nil
}
