package hardware

import (
	"context"
	"encoding/json"
	"golang.org/x/sys/windows"
	"os/exec"
	"path/filepath"
	"sync"
	"syscall"
	"unsafe"
)

var kernel = windows.NewLazySystemDLL("kernel32.dll")
var status = kernel.NewProc("GlobalMemoryStatusEx")
var cache = sync.OnceValue(func() uint64 {
	if groups, _, _ := kernel.NewProc("GetActiveProcessorGroupCount").Call(); groups != 1 {
		return 0
	}
	// SYSTEM_LOGICAL_PROCESSOR_INFORMATION on x64, RelationCache = 2.
	type record struct {
		Mask                 uint64
		Relation, Pad        uint32
		Level, Ways          byte
		Line                 uint16
		Size, Kind, Reserved uint32
	}
	proc := kernel.NewProc("GetLogicalProcessorInformation")
	var size uint32
	proc.Call(0, uintptr(unsafe.Pointer(&size)))
	if size == 0 || size > 1<<20 {
		return 0
	}
	records := make([]record, (size+31)/32)
	if ok, _, _ := proc.Call(uintptr(unsafe.Pointer(&records[0])), uintptr(unsafe.Pointer(&size))); ok == 0 {
		return 0
	}
	var sum uint64
	for _, r := range records {
		if r.Relation == 2 && r.Kind != 1 {
			sum += uint64(r.Size)
		}
	}
	return sum
})

func Memory() (Stats, error) {
	var s struct {
		Length, Load                                   uint32
		Total, Free, Page, Commit, Virtual, Avail, Ext uint64
	}
	s.Length = uint32(unsafe.Sizeof(s))
	if ok, _, e := status.Call(uintptr(unsafe.Pointer(&s))); ok == 0 {
		return Stats{}, e
	}
	return Stats{s.Total, s.Free, s.Commit, cache()}, nil
}
func Modules(ctx context.Context) ([]Module, error) {
	root, e := windows.GetSystemDirectory()
	if e != nil {
		return nil, e
	}
	cmd := exec.CommandContext(ctx, filepath.Join(root, "WindowsPowerShell", "v1.0", "powershell.exe"), "-NoProfile", "-NonInteractive", "-Command", `
 $ErrorActionPreference='Stop'
 [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
 function Get-KosField($s){if($s -and $s.Trim() -notmatch '^(Unknown|None|N/A|Default string|To be filled by O.E.M.|0+|F+)$'){$s.Trim()}}
 function Get-KosRate($n){if($n -and $n -notin @(65535,4294967295)){[uint32]$n}else{0}}
 $items=@(Get-CimInstance Win32_PhysicalMemory | ForEach-Object {
 $legacy=$_.MemoryType
 $type=switch($_.SMBIOSMemoryType){24{'DDR3'} 26{'DDR4'} 34{'DDR5'} default{if($legacy -eq 24){'DDR3'}}}
 [PSCustomObject]@{Slot=(Get-KosField $_.DeviceLocator);Manufacturer=(Get-KosField $_.Manufacturer);Model=(Get-KosField $_.PartNumber);Serial=(Get-KosField $_.SerialNumber);Type=$type;Capacity=[uint64]$_.Capacity;Rated=(Get-KosRate $_.Speed);Configured=(Get-KosRate $_.ConfiguredClockSpeed)}
 })
 ConvertTo-Json -Compress -InputObject $items`)
	cmd.SysProcAttr = &syscall.SysProcAttr{HideWindow: true}
	raw, e := cmd.Output()
	if e != nil {
		return nil, e
	}
	var m []Module
	e = json.Unmarshal(raw, &m)
	return m, e
}
