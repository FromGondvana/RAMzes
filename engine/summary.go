package engine

import (
	"kos/monitor"
	"strings"
)

// Summary explains the outcome without implying that one physical module was tested.
type Summary struct{ RU, EN string }

func (r Report) Explain() Summary {
	bench := r.Config.Mode == "benchmark"
	switch {
	case r.Errors > 0 || r.Status == "errors":
		s := Summary{
			"При чтении данные отличались от записанных. Сохраните отчёт и повторите проверку. Если ошибка повторится, проверьте память с загрузочного носителя. По этому отчёту нельзя определить неисправную планку.",
			"The values read back did not match the data written. Save the report and repeat the test. If it happens again, run a bootable memory test. This report cannot identify a faulty module.",
		}
		if r.Status == "cancelled" || r.Status == "failed" {
			s.RU = "Проверка прервалась, но уже выявила ошибки. " + s.RU
			s.EN = "The test stopped after detecting errors. " + s.EN
		}
		return s
	case r.Status == "cancelled" && bench:
		return Summary{"Измерения остановлены. Для сравнения скорости повторите весь набор при той же нагрузке.", "Measurements stopped. Repeat the full set under the same load to compare performance."}
	case r.Status == "cancelled" && r.Config.Continuous:
		return Summary{"До остановки ошибок не обнаружено. Счётчик этапов относится к последнему проходу. Для проверки с фиксированным числом проходов отключите режим «До остановки».", "No mismatches were found before the run stopped. The step count covers the last pass. Turn off Continuous for a fixed number of passes."}
	case r.Status == "cancelled":
		return Summary{"Проверка остановлена. Нулевой счётчик ошибок относится только к выполненной части. Запустите проверку заново и дождитесь завершения.", "Testing stopped. Zero errors only covers the portion tested. Run the test again and let it finish."}
	case r.Status == "failed":
		switch {
		case strings.HasPrefix(r.Message, monitor.Pressure.Error()):
			return Summary{"Для Windows и других программ осталось бы слишком мало свободной памяти. Закройте лишние программы или уменьшите объём теста и повторите запуск.", "The run could not keep enough memory free for Windows and other apps. Close other apps or reduce the test size and try again."}
		case strings.HasPrefix(r.Message, "NtAllocateVirtualMemory"):
			return Summary{"Windows не удалось выделить память. Уменьшите объём теста и повторите запуск.", "Windows could not allocate memory. Reduce the test size and try again."}
		case strings.HasPrefix(r.Message, "another RAMzes"), strings.HasPrefix(r.Message, "another KOS"):
			return Summary{"В другом окне или терминале уже идёт проверка или измерение. Дождитесь окончания и повторите запуск.", "Another test or benchmark is running. Wait for it to finish and try again."}
		case strings.HasPrefix(r.Message, "invalid test configuration"):
			return Summary{"Не удалось начать работу с выбранными параметрами. Проверьте объём памяти, число потоков и параметры режима.", "The selected settings are invalid. Check memory size, thread count and mode settings."}
		}
		return Summary{"Запуск завершился с технической ошибкой. Повторите запуск. Если проблема сохранится, передайте специалисту отчёт с техническими сведениями.", "The run failed. Try again. If the problem persists, share the report and its technical details with support."}
	case r.Status == "completed" && bench:
		return Summary{"Скорость показывает, сколько данных передаётся за секунду, а задержка — сколько времени занимает одно обращение к памяти. Для поиска ошибок запустите «Проверку памяти».", "Memory bandwidth shows how much data moves per second. Latency is the time for one memory access. Use Memory Test to check for errors."}
	case r.Status == "completed":
		return Summary{"Все прочитанные данные совпали с записанными. Проверка охватила только ту часть памяти, которую выделила Windows. Если сбои повторяются, проверьте память с загрузочного носителя.", "No mismatches were found in the memory allocated by Windows. This covers only part of your RAM. If problems persist, run a bootable memory test."}
	default:
		return Summary{}
	}
}
