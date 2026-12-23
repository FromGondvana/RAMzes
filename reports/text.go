package reports

import (
	"fmt"
	"kos/engine"
	"strings"
	"time"
)

// Text is a readable summary. JSON and CSV keep the full machine-readable values.
func Text(r engine.Report, lang string) []byte {
	t := func(ru, en string) string {
		if lang == "ru" {
			return ru
		}
		return en
	}
	var b strings.Builder
	line := func(parts ...any) { fmt.Fprintln(&b, parts...) }
	c := r.Config
	modes := map[string]string{
		"quick":     t("Быстрая проверка", "Quick test"),
		"standard":  t("Тщательная проверка", "Thorough test"),
		"deep":      t("Длительная проверка", "Extended test"),
		"custom":    t("Своя проверка", "Custom test"),
		"benchmark": t("Производительность", "Benchmark"),
	}
	statuses := map[string]string{
		"completed": t("Завершено", "Completed"),
		"errors":    t("Обнаружены ошибки", "Mismatches detected"),
		"cancelled": t("Остановлено", "Stopped"),
		"failed":    t("Не удалось завершить запуск", "Run failed"),
	}
	line("RAMzes ·", modes[c.Mode], "·", r.Started.Format("2006-01-02 15:04:05 -07:00"))
	line(statuses[r.Status])
	s := r.Explain()
	line(t(s.RU, s.EN))
	line()
	line(t("Время работы", "Duration"), "—", fmt.Sprintf("%.3f", r.Seconds), t("с", "s"))
	if c.MiB > 0 {
		line(t("Объём теста", "Test size"), "—", c.MiB, t("МиБ", "MiB"))
	}
	if c.Threads > 0 {
		line(t("Задано потоков", "Configured threads"), "—", c.Threads)
	}
	if r.Steps > 0 {
		if c.Continuous && r.Pass > 0 {
			line(t("Последний проход", "Last pass"), "—", r.Pass)
		} else if c.Mode != "benchmark" && c.Passes > 0 {
			line(t("Запланировано проходов", "Planned passes"), "—", c.Passes)
		}
		line(t("Завершено этапов", "Steps completed"), "—", r.Done, t("из", "of"), r.Steps)
	}
	if c.Mode == "benchmark" {
		if len(r.Results) > 0 {
			line()
			line(t("Чем выше скорость в ГБ/с и чем ниже задержка в нс, тем быстрее доступ к данным.", "Higher bandwidth in GB/s and lower latency in ns indicate faster access."))
			ops := map[string]string{"Read": "Чтение", "Write": "Запись", "Random": "Случайное чтение", "Copy": "Копирование", "Pointer chasing": "Задержка"}
			cache := false
			for _, v := range r.Results {
				op := v.Operation
				if name := ops[op]; name != "" {
					op = t(name, op)
				}
				value, unit := v.GBs, t("ГБ/с", "GB/s")
				if v.NS > 0 {
					value, unit = v.NS, t("нс", "ns")
				}
				line(op, "·", t("потоки", "threads"), v.Threads, "—", fmt.Sprintf("%.2f", value), unit)
				cache = cache || v.CacheRisk
			}
			if cache {
				line(t("Кеш процессора мог заметно повлиять на измерения.", "CPU cache may have strongly affected these values."))
			}
		}
	} else {
		if r.Steps > 0 || r.Errors > 0 {
			line(t("Ошибки данных", "Mismatches"), "—", r.Errors)
		}
		if len(c.Algorithms) > 0 && r.Steps > 0 {
			line(t("Выбранные проверки", "Selected checks"), "—", strings.Join(c.Algorithms, ", "))
			line(t("Один этап — одна проверка за один проход.", "One step is one check in a single pass."))
		}
	}
	if r.Application != "" {
		line()
		line(r.Application)
	}
	if r.Message != "" && r.Message != "context canceled" {
		line(t("Технические сведения", "Technical details"), "—", r.Message)
	}
	if len(r.Faults) > 0 {
		line()
		line(t("Ошибки в выделенной памяти. Слева записанное значение, справа прочитанное.", "Memory mismatches. Written values are on the left, values read back on the right."))
		for _, f := range r.Faults {
			line(f.At.Format(time.RFC3339Nano), f.Algorithm, t("· проход", "· pass"), f.Pass, t("· смещение", "· offset"), f.Offset, t("байт", "bytes"), "·", f.Expected, "→", f.Actual)
		}
	}
	return []byte(strings.ReplaceAll(b.String(), "\n", "\r\n"))
}
