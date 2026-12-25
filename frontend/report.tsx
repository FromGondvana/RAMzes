import { Bits, FaultMap } from "./diagnostics";
import {
  Activity,
  ArrowRight,
  CircleCheck,
  Gauge,
  PauseCircle,
  Square,
  TriangleAlert,
} from "lucide-react";
import { Checks, explanation, type T } from "./checks";
import { human } from "./guided";
import type { Run } from "./main";

const operations: Record<string, string> = {
  Read: "Чтение",
  Write: "Запись",
  Copy: "Копирование",
  Random: "Случайное чтение",
  "Pointer chasing": "Цепочка чтений",
};

function Measurements({ x, t }: { x: Run; t: T }) {
  const rows = x.Results || [];
  if (!rows.length) return null;
  return (
    <section className="measurements">
      {(["GBs", "NS"] as const).map((key) => {
        const sub = rows.filter((v) => v[key] > 0);
        if (!sub.length) return null;
        const max = Math.max(...sub.map((v) => v[key]));
        return (
          <div key={key}>
            <header>
              <h3>
                {key === "GBs"
                  ? t("Скорость · ГБ/с", "Bandwidth · GB/s")
                  : t("Задержка · нс", "Latency · ns")}
              </h3>
              <small>
                {key === "GBs"
                  ? t("Больше — быстрее", "Higher is faster")
                  : t("Меньше — быстрее", "Lower is faster")}
              </small>
            </header>
            {sub.map((v) => (
              <div className="bar" key={v.Operation + v.Threads}>
                <span>
                  {t(operations[v.Operation] || v.Operation, v.Operation)}
                </span>
                <small>
                  {t("Потоки", "Threads")} · {v.Threads}
                </small>
                <i
                  style={{
                    width: (100 * v[key]) / max + "%",
                    background:
                      v.Threads === 1 ? "var(--accent)" : "var(--blue)",
                  }}
                />
                <code>
                  {v[key].toLocaleString(t("ru", "en"), {
                    minimumFractionDigits: 2,
                    maximumFractionDigits: 2,
                  })}
                </code>
              </div>
            ))}
          </div>
        );
      })}
      <p>
        {t(
          "Сравнивайте одну и ту же операцию при одинаковом объёме памяти и похожей фоновой нагрузке. Для каждой операции показана медиана замеров.",
          "Compare the same operation at the same memory size under a similar background load. Each value is the median of the measurements.",
        )}
      </p>
      {rows.some((v) => v.CacheRisk) && (
        <p className="warn">
          {t(
            "Размер кеша процессора неизвестен или объём теста слишком мал. Кеш мог заметно повлиять на скорость. Попробуйте увеличить объём в пределах безопасного лимита.",
            "CPU cache size is unknown or the test size is small. Cache may strongly affect the results. Try a larger size within the safe limit.",
          )}
        </p>
      )}
    </section>
  );
}

function Details({ x, t }: { x: Run; t: T }) {
  const [first] = x.Faults || [];
  const c = x.Config;
  return (
    <>
      {first && (
        <p className="bad">
          {t("Первая ошибка", "First mismatch")} · {first.Algorithm} ·{" "}
          {t("проход", "pass")} {first.Pass}
        </p>
      )}
      {first && (
        <>
          <Bits f={first} t={t} showGrid />
          <FaultMap x={x} t={t} />
        </>
      )}
      <details>
        <summary>{t("Технические сведения", "Technical details")}</summary>
        <p>
          {x.Application || t("Архивный отчёт", "Archived report")} ·{" "}
          {t("Потоки", "Threads")} {c.Threads} · {c.MiB} {t("МиБ", "MiB")}
          {c.Mode === "benchmark" && (
            <>
              {" "}
              · {t("Блок", "Block")} {c.BlockKiB} {t("КиБ", "KiB")} ·{" "}
              {t("Повторы", "Samples")} {c.Rounds}
            </>
          )}
          {c.Algorithms?.includes("Bit Fade") && (
            <>
              {" "}
              · Bit Fade 2 × {c.FadeSeconds} {t("с", "s")}
            </>
          )}
        </p>
        {c.StopOnError && (
          <p>
            {t(
              "Включена остановка при первой ошибке.",
              "Stop on first error enabled.",
            )}
          </p>
        )}
        {x.Message && <p>{x.Message}</p>}
        {first && (
          <>
            <p>
              {t(
                "Смещение показывает место в выделенной памяти в байтах. Слева записанное значение, справа прочитанное. Несколько ошибок могут относиться к одному и тому же месту.",
                "The offset is a position in the allocated memory in bytes. The written value is on the left and the value read back is on the right. Multiple mismatches can occur at one location.",
              )}
            </p>
            <ol className="faults">
              {x.Faults?.map((f, i) => (
                <li key={i}>
                  {f.Algorithm} · {t("Проход", "Pass")} {f.Pass} ·{" "}
                  {t("Смещение", "Offset")} +{f.Offset} · {f.At}
                  <code>
                    {f.Expected} → {f.Actual}
                  </code>
                  <Bits f={f} t={t} />
                  {f.Rereads && (
                    <code>
                      {t("Повторные чтения", "Immediate rereads")} ·{" "}
                      {f.Rereads.join(" · ")}
                    </code>
                  )}
                </li>
              ))}
            </ol>
          </>
        )}
      </details>
    </>
  );
}

function Progress({
  x,
  t,
  clock,
}: {
  x: Run;
  t: T;
  clock: (n: number) => string;
}) {
  const remaining = x.EstimatedTotal - x.Seconds;
  const bench = x.Config.Mode === "benchmark";
  return (
    <>
      <header>
        <b>
          {(bench
            ? t(operations[x.Current] || x.Current, x.Current)
            : x.Current) || t("Подготовка", "Preparing")}
        </b>
        {!bench && (
          <code>
            {t("Проход", "Pass")} {x.Pass || 1}
            {!x.Config.Continuous && " / " + x.Config.Passes}
          </code>
        )}
      </header>
      {!bench && (
        <p>
          {explanation(t, x.Current)}{" "}
          {x.Current === "Bit Fade" &&
            t(
              `Две паузы по ${x.Config.FadeSeconds} с.`,
              `Two waits of ${x.Config.FadeSeconds} s each.`,
            )}
        </p>
      )}
      <progress
        aria-label={t("Завершено этапов", "Steps completed")}
        value={x.Done}
        max={x.Steps || 1}
      />
      <header>
        <small>
          {t("Завершено этапов", "Steps completed")} {x.Done} / {x.Steps || "—"}
        </small>
        <small>
          {!bench &&
            (x.Config.Continuous
              ? t("До ручной остановки", "Until stopped")
              : remaining > 1
                ? t("Осталось примерно ", "About ") + clock(remaining)
                : x.Config.Passes > 1
                  ? t(
                      "Оценка времени после первого прохода",
                      "ETA after first pass",
                    )
                  : "")}
        </small>
      </header>
      {x.WaitEndsAt > x.Seconds ? (
        <b className="good">
          {t("До конца паузы ", "Wait ends in ")}
          {clock(Math.ceil(x.WaitEndsAt - x.Seconds))}
        </b>
      ) : (
        x.ChecksTotal > x.Config.Threads &&
        x.Done < x.Steps && (
          <small>
            {t("Текущий этап", "Current step")} ·{" "}
            {Math.floor((x.Checks / x.ChecksTotal) * 100)}%
          </small>
        )
      )}
      {x.Errors > 0 && (
        <p className="bad">
          {t(
            "Прочитанные данные отличаются от записанных. Сохраните отчёт после остановки.",
            "Read values differ from what was written. Save the report after the test stops.",
          )}
        </p>
      )}
    </>
  );
}

function outcome(x: Run, t: T) {
  const bench = x.Config.Mode === "benchmark";
  if (x.Status === "running")
    return {
      icon: Activity,
      title: bench
        ? t("Измеряем скорость и задержку", "Measuring bandwidth and latency")
        : t("Идёт проверка", "Testing memory"),
    };
  if (x.Status === "partial")
    return {
      icon: TriangleAlert,
      tone: "warn",
      title: t(
        "Промежуточный отчёт с ошибками",
        "Partial report with mismatches",
      ),
    };
  if (x.Errors > 0 || x.Status === "errors")
    return {
      icon: TriangleAlert,
      tone: "bad",
      title:
        x.Status === "cancelled"
          ? t(
              "Проверка остановлена, найдены ошибки",
              "Test stopped with mismatches",
            )
          : x.Status === "failed"
            ? t(
                "Сбой проверки, найдены ошибки",
                "Test failed after detecting mismatches",
              )
            : t("Обнаружены ошибки", "Memory mismatches detected"),
    };
  if (x.Status === "completed")
    return bench
      ? { icon: Gauge, title: t("Измерения завершены", "Benchmark complete") }
      : {
          icon: CircleCheck,
          tone: "good",
          title: t(
            "Проверка завершена без ошибок",
            "Test complete. No errors found",
          ),
        };
  if (x.Status === "cancelled")
    return {
      icon: PauseCircle,
      tone: "warn",
      title: bench
        ? t("Измерения остановлены", "Benchmark stopped")
        : t("Проверка остановлена", "Test stopped"),
    };
  return {
    icon: TriangleAlert,
    tone: "warn",
    title: t("Не удалось завершить запуск", "Run could not finish"),
  };
}

export function Report({
  x,
  t,
  clock,
  stop,
  history,
}: {
  x: Run;
  t: T;
  clock: (s: number) => string;
  stop?: () => void;
  history?: () => void;
}) {
  const c = x.Config,
    bench = c.Mode === "benchmark",
    active = x.Status === "running";
  const { icon: Icon, tone, title } = outcome(x, t);
  const modes: Record<string, string> = {
    quick: t("Быстрая", "Quick"),
    standard: t("Тщательная", "Thorough"),
    deep: t("Длительная", "Extended"),
    custom: t("Своя", "Custom"),
  };
  const elapsed =
    x.Seconds > 0 && x.Seconds < 1 ? t("< 1 с", "< 1 s") : clock(x.Seconds);
  const steps = x.Steps ? `${x.Done} ${t("из", "of")} ${x.Steps}` : "—";
  const errorLabel = t("Ошибки данных", "Mismatches");
  const metrics = bench
    ? [
        [t("Объём теста", "Test size"), c.MiB ? human(c.MiB, t) : "—"],
        [
          t("Потоки", "Threads"),
          c.Threads > 1 ? t("1 и ", "1 and ") + c.Threads : c.Threads,
        ],
        [t("Время", "Elapsed"), elapsed],
        [t("Готово результатов", "Results ready"), steps],
      ]
    : [
        [t("Проверка", "Test"), modes[c.Mode] || c.Mode],
        [t("Объём теста", "Test size"), c.MiB ? human(c.MiB, t) : "—"],
        [t("Время", "Elapsed"), elapsed],
        [errorLabel, x.Steps || x.Errors ? x.Errors : "—"],
      ];
  const unsaved = x.Message?.includes("• History:");
  return (
    <>
      <section className="result" aria-live="polite">
        <header>
          <h3 className={tone}>
            <Icon size={22} />
            {title}
          </h3>
          {active && stop && (
            <button className="stop" onClick={stop}>
              <Square size={14} />
              {t("Остановить", "Stop")}
            </button>
          )}
          {!active && history && !unsaved && (
            <button onClick={history}>
              {t("К отчёту", "Report")}
              <ArrowRight size={14} />
            </button>
          )}
        </header>
        {!active && x.Description && (
          <p className="verdict">{t(x.Description.RU, x.Description.EN)}</p>
        )}
        {unsaved && (
          <p className="warn">
            {t(
              "Не удалось сохранить этот запуск в истории.",
              "Could not save this run to history.",
            )}
          </p>
        )}
        <div className="metrics">
          {metrics.map(([k, v]) => (
            <div key={k}>
              <small>{k}</small>
              <strong className={x.Errors && k === errorLabel ? "bad" : ""}>
                {v}
              </strong>
            </div>
          ))}
        </div>
        {active ? (
          <Progress x={x} t={t} clock={clock} />
        ) : (
          <>
            {!bench && x.Steps > 0 && !history && (
              <p>
                {c.Continuous
                  ? t(
                      `В проходе №${x.Pass} завершено этапов`,
                      `Steps completed in pass ${x.Pass}`,
                    )
                  : t("Завершено этапов", "Steps completed")}{" "}
                <b>{steps}</b>.{" "}
                {t(
                  "Один этап — одна проверка за один проход.",
                  "One step is one check in a single pass.",
                )}
                {x.Done < x.Steps &&
                  x.Current &&
                  " " +
                    t("Последняя проверка", "Last check") +
                    " — " +
                    x.Current +
                    "."}
              </p>
            )}
            {(!history || x.Message || x.Errors > 0) && <Details x={x} t={t} />}
          </>
        )}
      </section>
      {bench && <Measurements x={x} t={t} />}
      {!active &&
        !history &&
        !bench &&
        x.Steps > 0 &&
        !!c.Algorithms?.length && (
          <section className="catalog">
            <header>
              <h3>{t("Выбранные проверки", "Selected checks")}</h3>
              <small>
                {c.Continuous
                  ? t("До остановки", "Continuous")
                  : t("Запланировано проходов", "Planned passes") +
                    " · " +
                    c.Passes}
              </small>
            </header>
            <Checks t={t} names={c.Algorithms} />
          </section>
        )}
    </>
  );
}
