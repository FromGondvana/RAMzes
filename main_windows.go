package main

import (
	"context"
	"embed"
	"encoding/json"
	"errors"
	"github.com/wailsapp/wails/v2"
	"github.com/wailsapp/wails/v2/pkg/options"
	"github.com/wailsapp/wails/v2/pkg/options/assetserver"
	"github.com/wailsapp/wails/v2/pkg/runtime"
	"kos/engine"
	"kos/hardware"
	"kos/reports"
	"kos/version"
	"os"
	"sync"
	"time"
)

//go:embed all:frontend/dist
var assets embed.FS

type App struct {
	ready   chan struct{}
	ctx     context.Context
	mu      sync.Mutex
	cancel  context.CancelFunc
	done    chan struct{}
	report  engine.Report
	closing bool
}
type State struct {
	Credit     string
	Version    string
	Memory     hardware.Stats
	Report     engine.Report
	MaxThreads int
	Names      []string
}

func (a *App) State() State {
	s, _ := hardware.Memory()
	a.mu.Lock()
	defer a.mu.Unlock()
	r := a.report
	if r.Status == "running" {
		r.Seconds = time.Since(r.Started).Seconds()
	}
	return State{version.Credit, version.Number, s, r, engine.Threads(), engine.Names()}
}
func (a *App) Modules() ([]hardware.Module, error) {
	<-a.ready
	ctx, cancel := context.WithTimeout(a.ctx, 15*time.Second)
	defer cancel()
	return hardware.Modules(ctx)
}
func (a *App) Start(c engine.Config) error {
	<-a.ready
	a.mu.Lock()
	defer a.mu.Unlock()
	if a.cancel != nil || a.closing {
		return errors.New("busy")
	}
	ctx, cancel := context.WithCancel(a.ctx)
	a.cancel = cancel
	a.report = engine.Report{Started: time.Now(), Config: c, Status: "running"}
	done := make(chan struct{})
	a.done = done
	go func() {
		defer close(done)
		defer cancel()
		r := engine.Run(ctx, c, func(p engine.Report) { a.mu.Lock(); a.report = p; a.mu.Unlock() })
		if e := reports.Save(r); e != nil {
			r.Message += " • History: " + e.Error()
		}
		a.mu.Lock()
		a.report = r
		a.cancel = nil
		a.mu.Unlock()
	}()
	return nil
}
func (a *App) Stop() {
	a.mu.Lock()
	defer a.mu.Unlock()
	if a.cancel != nil {
		a.cancel()
	}
}
func (a *App) History() ([]string, error)            { return reports.List() }
func (a *App) Load(id string) (engine.Report, error) { return reports.Load(id) }
func (a *App) Export(id, format string) (string, error) {
	<-a.ready
	r, e := reports.Load(id)
	if e != nil {
		return "", e
	}
	var b []byte
	switch format {
	case "txt-ru", "txt-en":
		b = reports.Text(r, format[4:])
		format = "txt"
	case "csv":
		b, e = reports.CSV(r)
	case "json":
		b, e = json.MarshalIndent(r, "", "  ")
	default:
		return "", errors.New("invalid format")
	}
	if e != nil {
		return "", e
	}
	path, e := runtime.SaveFileDialog(a.ctx, runtime.SaveDialogOptions{DefaultFilename: "RAMzes-" + r.Started.Format("20060102-150405") + "." + format, Filters: []runtime.FileFilter{{DisplayName: format, Pattern: "*." + format}}})
	if path == "" || e != nil {
		return "", e
	}
	return path, os.WriteFile(path, b, 0600)
}
func main() {
	a := &App{ready: make(chan struct{})}
	e := wails.Run(&options.App{Title: version.Title, Width: 1180, Height: 790, MinWidth: 960, MinHeight: 660, AssetServer: &assetserver.Options{Assets: assets}, Bind: []interface{}{a},
		OnStartup: func(ctx context.Context) { a.ctx = ctx; close(a.ready) },
		OnBeforeClose: func(context.Context) bool {
			a.mu.Lock()
			a.closing = true
			done := a.done
			a.mu.Unlock()
			a.Stop()
			if done != nil {
				<-done
			}
			return false
		}})
	if e != nil {
		panic(e)
	}
}
