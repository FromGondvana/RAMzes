package engine

// Summary explains the outcome without implying that one physical module was tested.
type Summary struct{ RU, EN string }

func (r Report) Explain() Summary {
	switch {
	case r.Errors > 0 || r.Status == "errors":
		return Summary{"Прочитанные данные отличаются от записанных. Сохраните отчёт и повторите тест. Определить неисправную планку по этим ошибкам нельзя.", "Read data did not match the written values. Save this report and repeat the test. These errors cannot identify a faulty module."}
	case r.Status == "cancelled":
		return Summary{"Запуск остановлен. Результаты охватывают только выполненные этапы.", "The run was stopped. Results cover only the completed steps."}
	case r.Status == "failed":
		return Summary{"Не удалось завершить запуск. Причина указана в техническом сообщении.", "The run failed. See the technical message for the cause."}
	case r.Status == "completed" && r.Config.Mode == "benchmark":
		return Summary{"Измерены скорость и задержка доступа к памяти. На них влияют кеш процессора и фоновые задачи. Проверка стабильности выполняется отдельно.", "Measured memory bandwidth and latency. CPU caches and background activity affect the results. Run a separate test for stability."}
	case r.Status == "completed":
		return Summary{"В проверенном объёме расхождений не обнаружено. Windows не позволяет проверить всю физическую память или отдельную планку.", "No mismatches were found in the tested buffer. Testing inside Windows cannot cover all physical memory or isolate a particular module."}
	default:
		return Summary{}
	}
}
