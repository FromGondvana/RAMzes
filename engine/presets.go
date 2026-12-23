package engine

import "kos/monitor"
import "kos/hardware"

// PresetMiB selects a safe size for the desktop's one-click tests.
// Manual mode and CLI keep their existing automatic size.
func PresetMiB(mode string, reserve int, s hardware.Stats) int {
	limit := monitor.Limit(s, reserve)
	if mode == "quick" {
		return min(512, limit)
	}
	return min(limit, int(s.Available/monitor.MiB)/2)
}

func rounds(name string) int {
	switch name {
	case "Walking Ones", "Walking Zeros":
		return 64
	case "Modulo Pattern":
		return 20
	case "Checkerboard Pattern", "Bit Fade":
		return 2
	}
	return 1
}
