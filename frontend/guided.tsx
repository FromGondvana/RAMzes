import React from "react";
import {
  Zap,
  ShieldCheck,
  Layers3,
  Play,
  Square,
  CircleCheck,
  TriangleAlert,
  PauseCircle,
  Activity,
  ArrowRight,
} from "lucide-react";
import type { Run, State, Config } from "./main";
type T = (ru: string, en: string) => string;
export function explanation(t: T, n: string) {
  const names: Record<string, string> = {
    "Address Pattern": t(
      "Записываем разные значения в разные участки и проверяем, что они не перепутались.",
      "Checking that different locations retain their own values.",
    ),
    "Checkerboard Pattern": t(
      "Чередуем нули и единицы, затем меняем их местами и проверяем результат.",
      "Alternating bits and checking both patterns.",
    ),
    "Random Data Pattern": t(
      "Записываем псевдослучайные данные и сверяем их с образцом.",
      "Writing a pseudorandom pattern and comparing it to the reference.",
    ),
    "Moving Inversions": t(
      "Проверяем и меняем биты сначала в одном направлении, затем в обратном.",
      "Checking and flipping bits in both directions.",
    ),
    "Block Move": t(
      "Копируем блоки данных и проверяем оригинал и копию.",
      "Copying data and checking the original and the copy.",
    ),
    "Modulo Pattern": t(
      "Проверяем, не изменились ли данные после записи в соседние участки.",
      "Checking for changes after writes to nearby locations.",
    ),
    "Walking Ones": t(
      "По очереди включаем каждый бит и проверяем, что остальные выключены.",
      "Setting one bit at a time and checking all other bits stay clear.",
    ),
    "Walking Zeros": t(
      "По очереди выключаем каждый бит и проверяем остальные.",
      "Clearing a single bit at a time and checking all the others.",
    ),
    "Bit Fade": t(
      "Оставляем данные в покое и читаем их после паузы. Всего две паузы.",
      "Leaving data untouched, then reading it back. There are two waits.",
    ),
  };
  return names[n] || "";
}
export function human(n: number, t: T) {
  return n >= 1024
    ? (n / 1024).toLocaleString(t("ru", "en"), { maximumFractionDigits: 2 }) +
        t(" ГиБ", " GiB")
    : Math.floor(n) + t(" МиБ", " MiB");
}
export function Guide({
  t,
  limit,
  m,
  start,
  busy,
  issue,
}: {
  t: T;
  limit: number;
  m: State["Memory"];
  start: (mode: string) => void;
  busy: boolean;
  issue: string;
}) {
  const large = Math.min(limit, Math.floor(m.Available / 2 ** 21));
  const cards = [
    {
      id: "quick",
      title: t("Быстрая", "Quick"),
      icon: Zap,
      text: t(
        "Для первого запуска. Две базовые проверки на небольшом объёме памяти.",
        "A first look. Two basic checks on a small buffer.",
      ),
    },
    {
      id: "standard",
      title: t("Тщательная", "Thorough"),
      icon: ShieldCheck,
      text: t(
        "После установки новой памяти. Шесть проверок с разными данными.",
        "For newly installed memory. Six checks using different patterns.",
      ),
    },
    {
      id: "deep",
      title: t("Длительная", "Extended"),
      icon: Layers3,
      text: t(
        "Если сбои повторяются. Три прохода всех проверок, включая 6 минут пауз.",
        "For recurring issues. Three full passes with six minutes of waits in total.",
      ),
    },
  ];
  return (
    <>
      <div className="lead">
        {t(
          "Выберите проверку. Объём памяти и нагрузка на процессор подбираются автоматически.",
          "Choose a test. Memory size and CPU workload are set automatically.",
        )}
      </div>
      <div className="choose">
        {cards.map(({ id, title, icon: Icon, text }, i) => (
          <button
            type="button"
            className={"preset p" + i}
            key={id}
            disabled={busy || !!issue}
            onClick={() => start(id)}
          >
            <span className="top">
              <Icon size={24} />
              {i === 1 && <em>{t("Рекомендуем", "Recommended")}</em>}
            </span>
            <b>{title}</b>
            <span className="desc">{text}</span>
            <span className="volume">
              {t("Объём", "Test size")} ≈{" "}
              {human(i === 0 ? Math.min(limit, 512) : large, t)}
            </span>
            <span className="trigger">
              <Play size={14} fill="currentColor" />
              {t("Запустить", "Start")}
            </span>
          </button>
        ))}
      </div>
      {issue && <p className="warn">{issue}</p>}
    </>
  );
}
export function Result({
  x,
  t,
  clock,
  stop,
  history,
}: {
  x: Run;
  t: T;
  clock: (n: number) => string;
  stop: () => void;
  history: () => void;
}) {
  const active = x.Status === "running",
    bad = x.Errors > 0,
    ok = x.Status === "completed" && !bad;
  const Icon = active
    ? Activity
    : bad || x.Status === "failed"
      ? TriangleAlert
      : ok
        ? CircleCheck
        : PauseCircle;
  const info = active
    ? t("Идёт проверка", "Testing memory")
    : bad
      ? t("Обнаружены ошибки", "Errors detected")
      : ok
        ? t(
            "Проверка завершена. Ошибок не найдено",
            "Test complete. No errors found",
          )
        : x.Status === "cancelled"
          ? t("Вы остановили проверку", "You stopped the test")
          : t("Проверку не удалось завершить", "Test could not finish");
  const remaining = x.EstimatedTotal - x.Seconds;
  const details = bad
    ? t(
        "Данные при чтении отличаются от записанных. Сохраните отчёт и повторите тест. По этому результату нельзя определить неисправную планку.",
        "Data read back differs from what was written. Save the report and retest. This does not identify a faulty module.",
      )
    : ok
      ? t(
          "В проверенном объёме данные совпали. Если сбои повторяются, проведите независимую загрузочную диагностику.",
          "All data matched in the tested buffer. For recurring issues, also run a bootable diagnostic.",
        )
      : x.Status === "cancelled"
        ? t(
            "Проверка неполная. Для заключения запустите её снова.",
            "The run is incomplete. Start again for a full result.",
          )
        : x.Message.includes("another RAMzes Tool") ||
            x.Message.includes("another KOS")
          ? t(
              "Уже идёт проверка в другом окне или терминале.",
              "A test is running in another window or terminal.",
            )
          : t(
              "Проверьте доступную память, закройте тяжёлые программы и повторите запуск.",
              "Check available memory, close large apps and try again.",
            );
  const labels: Record<string, string> = {
    quick: t("Быстрая", "Quick"),
    standard: t("Тщательная", "Thorough"),
    deep: t("Длительная", "Extended"),
    custom: t("Своя", "Custom"),
  };
  return (
    <section className="result" aria-live="polite">
      <header>
        <h3 className={bad ? "bad" : ok ? "good" : ""}>
          <Icon size={21} />
          {info}
        </h3>
        {active ? (
          <button className="stop" onClick={stop}>
            <Square size={14} />
            {t("Остановить", "Stop")}
          </button>
        ) : (
          <button onClick={history}>
            {t("К отчёту", "Report")}
            <ArrowRight size={14} />
          </button>
        )}
      </header>
      {!active && <p>{details}</p>}
      <div className="metrics">
        {[
          [t("Проверка", "Test"), labels[x.Config.Mode]],
          [
            t("Объём", "Test size"),
            x.Config.MiB ? human(x.Config.MiB, t) : "—",
          ],
          [t("Прошло", "Elapsed"), clock(x.Seconds)],
          [t("Ошибки", "Errors"), x.Errors],
        ].map(([k, v]) => (
          <div key={k}>
            <small>{k}</small>
            <strong className={bad && v === x.Errors ? "bad" : ""}>{v}</strong>
          </div>
        ))}
      </div>
      {active && (
        <>
          <header>
            <b>{x.Current || t("Подготовка", "Preparing")}</b>
            <code>
              {t("Проход", "Pass")} {x.Pass || 1}
              {!x.Config.Continuous && " / " + x.Config.Passes}
            </code>
          </header>
          <p>
            {explanation(t, x.Current)}{" "}
            {x.Current === "Bit Fade" &&
              x.Config.FadeSeconds + " " + t("с каждая.", "s each.")}
          </p>
          <progress value={x.Done} max={x.Steps || 1} />
          <header>
            <small>
              {t("Завершено этапов", "Steps completed")} {x.Done} /{" "}
              {x.Steps || "—"}
            </small>
            <small>
              {x.Config.Continuous
                ? t("До ручной остановки", "Until stopped")
                : remaining > 1
                  ? t("Осталось примерно ", "About ") + clock(remaining)
                  : x.Config.Passes > 1
                    ? t(
                        "Оценка времени после первого прохода",
                        "ETA after first pass",
                      )
                    : ""}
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
          {bad && <p className="bad">{details}</p>}
        </>
      )}
      {!!x.Message && x.Status !== "cancelled" && (
        <details>
          <summary>{t("Технические сведения", "Technical details")}</summary>
          <p>{x.Message}</p>
        </details>
      )}
    </section>
  );
}
