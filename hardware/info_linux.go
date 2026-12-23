package hardware

import (
	"context"
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func Modules(context.Context) ([]Module, error) { return nil, errors.New("CIM requires Windows") }
func Memory() (Stats, error) {
	b, e := os.ReadFile("/proc/meminfo")
	if e != nil {
		return Stats{}, e
	}
	var s Stats
	for _, line := range strings.Split(string(b), "\n") {
		var k string
		var n uint64
		fmt.Sscan(line, &k, &n)
		switch k {
		case "MemTotal:":
			s.Total = n * 1024
		case "MemAvailable:":
			s.Available = n * 1024
		}
	}
	read := func(name string) (uint64, error) {
		b, e := os.ReadFile("/sys/fs/cgroup/memory." + name)
		if e != nil {
			return 0, e
		}
		return strconv.ParseUint(strings.TrimSpace(string(b)), 10, 64)
	}
	if limit, e := read("max"); e == nil {
		used, e := read("current")
		if e != nil {
			return Stats{}, e
		}
		s.Available = min(s.Available, limit-min(limit, used))
		s.Total = min(limit, s.Total)
	}
	s.CommitFree = s.Available
	return s, nil
}
