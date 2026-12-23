package allocator

import (
	"syscall"
	"unsafe"
)

func Allocate(size int) ([]uint64, func() error, error) {
	b, e := syscall.Mmap(-1, 0, size, syscall.PROT_READ|syscall.PROT_WRITE, syscall.MAP_PRIVATE|syscall.MAP_ANON)
	if e != nil {
		return nil, nil, e
	}
	return unsafe.Slice((*uint64)(unsafe.Pointer(&b[0])), size/8), func() error { return syscall.Munmap(b) }, nil
}
