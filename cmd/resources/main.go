// Command resources creates Windows icon and version resources for both binaries.
package main

import (
	"bytes"
	_ "embed"
	"fmt"
	"github.com/tc-hib/winres"
	vi "github.com/tc-hib/winres/version"
	"image/png"
	"kos/version"
	"log"
	"os"
)

//go:embed icon.png
var logo []byte

func check(err error) {
	if err != nil {
		log.Fatal(err)
	}
}
func main() {
	img, err := png.Decode(bytes.NewReader(logo))
	check(err)
	icon, err := winres.NewIconFromResizedImage(img, []int{256, 128, 64, 48, 32, 24, 16})
	check(err)
	var rs winres.ResourceSet
	check(rs.SetIcon(winres.ID(3), icon)) // Wails' default AppIconID
	var v vi.Info
	_, err = fmt.Sscanf(version.Number, "v%d.%d.%d", &v.FileVersion[0], &v.FileVersion[1], &v.FileVersion[2])
	check(err)
	v.ProductVersion = v.FileVersion
	for key, value := range map[string]string{"FileDescription": "RAMzes Tool — Memory Diagnostics & Benchmark", "ProductName": version.Product, "CompanyName": "KOS LAB", "Comments": version.Credit, "FileVersion": version.Number, "ProductVersion": version.Number} {
		check(v.Set(0x409, key, value))
	}
	rs.SetVersionInfo(v)
	var out bytes.Buffer
	check(rs.WriteObject(&out, winres.ArchAMD64))
	for _, path := range []string{"resources_windows_amd64.syso", "cmd/kos/resources_windows_amd64.syso"} {
		check(os.WriteFile(path, out.Bytes(), 0644))
	}
}
