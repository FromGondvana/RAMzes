package allocator

import (
	"fmt"
	"golang.org/x/sys/windows"
	"unsafe"
)

// The NT API writes the base pointer directly to a pointer-sized out parameter.
var allocate = windows.NewLazySystemDLL("ntdll.dll").NewProc("NtAllocateVirtualMemory")

func Allocate(size int) ([]uint64, func() error, error) {
	var base *uint64
	region := uintptr(size)
	status, _, _ := allocate.Call(uintptr(windows.CurrentProcess()), uintptr(unsafe.Pointer(&base)), 0, uintptr(unsafe.Pointer(&region)), windows.MEM_COMMIT|windows.MEM_RESERVE, windows.PAGE_READWRITE)
	if int32(status) < 0 {
		return nil, nil, fmt.Errorf("NtAllocateVirtualMemory: NTSTATUS 0x%08X", uint32(status))
	}
	return unsafe.Slice(base, size/8), func() error { return windows.VirtualFree(uintptr(unsafe.Pointer(base)), 0, windows.MEM_RELEASE) }, nil
}
