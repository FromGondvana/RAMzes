import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import {
  Info,
  LayoutDashboard,
  MemoryStick,
  Settings,
  History,
  Gauge,
  Play,
  Square,
  ArrowUpRight,
  Download,
  Sun,
  Moon,
  ShieldCheck,
} from "lucide-react";
import "./style.css";
import { Guide, Result, explanation, human } from "./guided";
import { SlidersHorizontal, ChevronDown } from "lucide-react";
export type Config = {
  Mode: string;
  Guided?: boolean;
  MiB: number;
  Passes: number;
  Threads: number;
  FadeSeconds: number;
  BlockKiB: number;
  Rounds: number;
  Reserve: number;
  Continuous: boolean;
  Algorithms: string[];
};
export type Run = {
  Application?: string;
  Description?: { RU: string; EN: string };
  Config: Config;
  Started: string;
  Status: string;
  Message: string;
  Seconds: number;
  EstimatedTotal: number;
  WaitEndsAt: number;
  Checks: number;
  ChecksTotal: number;
  Done: number;
  Steps: number;
  Errors: number;
  Pass: number;
  Current: string;
  Results?: {
    Operation: string;
    Threads: number;
    GBs: number;
    NS: number;
    CacheRisk: boolean;
  }[];
  Faults?: {
    At: string;
    Algorithm: string;
    Pass: number;
    Offset: number;
    Expected: string;
    Actual: string;
  }[];
};
export type State = {
  Version: string;
  Credit: string;
  Memory: {
    Total: number;
    Available: number;
    CommitFree: number;
    Cache: number;
  };
  MaxThreads: number;
  Names: string[];
  Report: Run;
};
type Module = {
  Slot: string;
  Type: string;
  Manufacturer: string;
  Model: string;
  Serial: string;
  Capacity: number;
  Rated: number;
  Configured: number;
};
const api = (window as any).go.main.App as {
  State(): Promise<State>;
  Modules(): Promise<Module[]>;
  Start(c: Config): Promise<void>;
  Stop(): Promise<void>;
  History(): Promise<string[]>;
  Load(id: string): Promise<Run>;
  Export(id: string, fmt: string): Promise<string>;
};
const icons = [LayoutDashboard, MemoryStick, Gauge, History, Settings, Info];
const gib = (n: number) => (n / 2 ** 30).toFixed(2) + " GiB";
const clock = (s: number) =>
  [Math.floor(s / 3600), Math.floor(s / 60) % 60, Math.floor(s % 60)]
    .map((n) => String(n).padStart(2, "0"))
    .join(":");
function App() {
  const [page, go] = useState(1),
    [pending, wait] = useState(false),
    [advanced, open] = useState(false),
    [s, set] = useState<State>(),
    [modules, mods] = useState<Module[]>(),
    [series, plot] = useState<number[]>([]);
  const [lang, language] = useState(localStorage.lang || "ru"),
    [theme, color] = useState(localStorage.theme || "dark");
  const [cfg, configure] = useState<Config>({
    Mode: "quick",
    MiB: 0,
    Passes: 1,
    Threads: 1,
    FadeSeconds: 60,
    BlockKiB: 64,
    Rounds: 3,
    Reserve: Number(localStorage.reserve) || 1024,
    Continuous: false,
    Algorithms: ["Address Pattern"],
  });
  const [list, history] = useState<string[]>([]),
    [id, select] = useState(""),
    [detail, show] = useState<Run>(),
    [notice, say] = useState("");
  const update = (patch: Partial<Config>) => configure({ ...cfg, ...patch });
  const fail = (e: unknown) => say(String(e));
  useEffect(() => {
    let busy = false,
      first = true;
    async function poll() {
      if (busy) return;
      busy = true;
      try {
        const x = await api.State();
        set(x);
        if (first) {
          configure((c) => ({ ...c, Threads: Math.min(4, x.MaxThreads) }));
          first = false;
        }
        const m = x.Memory;
        if (m.Total)
          plot((a) => [...a.slice(-59), 100 * (1 - m.Available / m.Total)]);
      } catch (e) {
        fail(e);
      } finally {
        busy = false;
      }
    }
    poll();
    api
      .Modules()
      .then((x) => mods(x || []))
      .catch(() => mods([]));
    const timer = setInterval(poll, 1000);
    return () => clearInterval(timer);
  }, []);
  useEffect(() => {
    if (page === 3)
      api
        .History()
        .then((x) => {
          history(x);
          select(x[0] || "");
        })
        .catch(fail);
  }, [page, s?.Report.Status]);
  useEffect(() => {
    let active = true;
    show(undefined);
    if (id)
      api
        .Load(id)
        .then((x) => {
          if (active) show(x);
        })
        .catch(fail);
    return () => {
      active = false;
    };
  }, [id]);
  const t = (ru: string, en: string) => (lang === "ru" ? ru : en);
  const na = t("Недоступно", "Unavailable");
  if (!s)
    return <main style={{ color: "white" }}>{notice || "RAMzes Tool …"}</main>;
  const pages = [
    t("Обзор", "Dashboard"),
    t("Проверка памяти", "Memory Test"),
    t("Производительность", "Benchmark"),
    t("История", "History"),
    t("Настройки", "Settings"),
    t("Об утилите", "About"),
  ];
  const modes: Record<string, string> = {
    quick: t("Быстрая", "Quick"),
    standard: t("Тщательная", "Thorough"),
    deep: t("Длительная", "Extended"),
    custom: t("Свой", "Custom"),
    benchmark: "Benchmark",
  };
  const statuses: Record<string, string> = {
    completed: t("Завершено", "Completed"),
    running: t("Выполняется", "Running"),
    cancelled: t("Остановлено", "Cancelled"),
    failed: t("Прервано", "Failed"),
    errors: t("Есть ошибки", "Errors detected"),
  };
  const m = s.Memory,
    r = s.Report,
    running = r.Status === "running",
    bench = page === 2,
    custom = cfg.Mode === "custom";
  const free = Math.floor(Math.min(m.Available, m.CommitFree) / 2 ** 20),
    limit = Math.max(
      0,
      Math.min(
        Math.floor(free * 0.6),
        free - Math.max(cfg.Reserve, 1024) - 256,
      ),
    );
  const size = cfg.MiB || Math.min(512, limit);
  const issue =
    !Number.isInteger(cfg.Reserve) ||
    cfg.Reserve < 1024 ||
    cfg.Reserve > 1048576
      ? t("Проверьте резерв в настройках.", "Check reserve in settings.")
      : size > limit || !limit
        ? t("Недостаточно свободной памяти.", "Insufficient free memory.")
        : bench && (size < 16 || cfg.BlockKiB * 2 * cfg.Threads > 1024 * size)
          ? t(
              "Нужно от 16 МиБ и не менее двух блоков на поток.",
              "Allow at least 16 MiB and two blocks per thread.",
            )
          : "";
  const usage = m.Total ? 100 * (1 - m.Available / m.Total) : 0;
  const chart = (
    <svg className="chart" viewBox="0 0 590 100" preserveAspectRatio="none">
      <defs>
        <linearGradient id="fill" x1="0" x2="0" y1="0" y2="1">
          <stop stopColor="var(--accent)" stopOpacity=".32" />
          <stop offset="1" stopColor="var(--accent)" stopOpacity=".01" />
        </linearGradient>
      </defs>
      {[0, 25, 50, 75, 100].map((y) => (
        <path
          key={y}
          d={"M0 " + y + "H590"}
          stroke="var(--line)"
          strokeDasharray="3 4"
        />
      ))}
      {series.length > 0 && (
        <>
          <polygon
            points={[
              (60 - series.length) * 10 + ",100",
              ...series.map(
                (y, i) => (60 - series.length + i) * 10 + "," + (100 - y),
              ),
              "590,100",
            ].join(" ")}
            fill="url(#fill)"
          />
          <polyline
            points={series
              .map((y, i) => (60 - series.length + i) * 10 + "," + (100 - y))
              .join(" ")}
            stroke="var(--accent)"
            fill="none"
            strokeWidth="2"
            vectorEffect="non-scaling-stroke"
          />
          <circle
            cx="588"
            cy={100 - series.at(-1)!}
            r="2"
            fill="var(--accent)"
          />
        </>
      )}
    </svg>
  );
  const begin = async (next: Config) => {
    if (running || pending) return;
    wait(true);
    say("");
    try {
      await api.Start(next);
      set(await api.State());
      window.scrollTo(0, 0);
    } catch (e) {
      fail(e);
    } finally {
      wait(false);
    }
  };
  const help: Record<string, string> = {
    MiB: t(
      "Сколько памяти займёт проверка. Ноль — автоматически до 512 МиБ в ручном режиме. 1024 МиБ = 1 ГиБ.",
      "Memory used for testing. Zero selects up to 512 MiB in manual mode. 1024 MiB = 1 GiB.",
    ),
    Threads: t(
      "Сколько задач процессор выполняет одновременно. Больше потоков может ускорить тест, но замедлить другие программы.",
      "How many tasks the CPU runs at once. More can speed up testing but slow down other apps.",
    ),
    Passes: t(
      "Один проход — выполнение всех выбранных проверок по одному разу.",
      "One pass runs each selected check once.",
    ),
    FadeSeconds: t(
      "Сколько секунд ждать перед чтением данных. За проход будет две такие паузы.",
      "Seconds to wait before reading data back. Two waits per pass.",
    ),
    BlockKiB: t(
      "Размер порции данных для обработки и копирования.",
      "Amount of data processed or copied per block.",
    ),
    Rounds: t(
      "Повторы каждой операции. Показывается средний по порядку результат — медиана.",
      "Repeat count per operation. The middle result (median) is shown.",
    ),
    Reserve: t(
      "Сколько памяти оставить Windows и другим программам. Увеличьте, если продолжаете работать.",
      "Memory kept available for Windows and other apps. Increase if you keep working.",
    ),
  };
  const num = (
    key: keyof Config,
    label: string,
    min: number,
    max: number,
    step = 1,
  ) => (
    <label>
      {label}
      <input
        required
        type="number"
        min={min}
        max={max}
        step={step}
        value={cfg[key] as number}
        onChange={(e) => {
          const v = Number(e.target.value);
          update({ [key]: v });
          if (key === "Reserve" && e.target.validity.valid)
            localStorage.reserve = v;
        }}
      />
      <small className="hint">{help[key]}</small>
    </label>
  );
  const metric = (k: string, v: React.ReactNode) => (
    <div key={k}>
      <small>{k}</small>
      <strong>{v}</strong>
    </div>
  );
  const report = (x: Run) => {
    const rows = x.Results || [];
    return (
      <>
        <section>
          <header>
            <h3>
              {modes[x.Config.Mode]} · {statuses[x.Status]}
            </h3>
            <code>{clock(x.Seconds)}</code>
          </header>
          {x.Description && (
            <div className="explain">
              <img width="34" src="/ramzes.svg" alt="" />
              <div>
                <b>{x.Application || t("Архивный отчёт", "Archived report")}</b>
                <p>{t(x.Description.RU, x.Description.EN)}</p>
              </div>
            </div>
          )}
          <div className="metrics">
            {metric(t("Буфер", "Buffer"), x.Config.MiB + " MiB")}
            {metric(t("Потоки", "Threads"), x.Config.Threads)}
            {metric(t("Проход", "Pass"), x.Pass || "—")}
            {metric(
              t("Ошибки", "Errors"),
              <span className={x.Errors ? "bad" : ""}>{x.Errors}</span>,
            )}
          </div>
          <header>
            <span>{x.Current}</span>
            <code>
              {x.Done} / {x.Steps} ·{" "}
              {Math.floor((100 * x.Done) / (x.Steps || 1))}%
            </code>
          </header>
          {page === 3 && (
            <p>
              {x.Config.Mode === "benchmark"
                ? x.Config.BlockKiB + " KiB · " + x.Config.Rounds + " ×"
                : x.Config.Algorithms?.join(" · ")}
            </p>
          )}
          <progress value={x.Done} max={x.Steps || 1} />
          {x.Message && <p className="bad">{x.Message}</p>}
          {x.Status === "running" && (
            <button className="stop" onClick={() => api.Stop().catch(fail)}>
              <Square size={15} />
              {t("Остановить", "Stop")}
            </button>
          )}
        </section>
        {rows.length > 0 && (
          <section>
            {rows.some((v) => v.CacheRisk) && (
              <p className="warn">
                {t(
                  "Возможно влияние кеша. Эти результаты нельзя считать измерением только ОЗУ.",
                  "Cache size unknown or buffer too small. Results may reflect cache performance.",
                )}
              </p>
            )}
            {(["GBs", "NS"] as const).map((key) => {
              const sub = rows.filter((v) => v[key] > 0);
              return sub.length ? (
                <div key={key}>
                  <h3>
                    {key === "GBs"
                      ? t("Пропускная способность · ГБ/с", "Bandwidth · GB/s")
                      : t("Задержка · нс", "Latency · ns")}
                  </h3>
                  {sub.map((v) => (
                    <div className="bar" key={v.Operation + v.Threads}>
                      <span>
                        {v.Operation} × {v.Threads}
                      </span>
                      <i
                        style={{
                          width:
                            (100 * v[key]) /
                              Math.max(...sub.map((z) => z[key])) +
                            "%",
                          background:
                            v.Threads === 1 ? "var(--accent)" : "#859bf7",
                        }}
                      />
                      <code>{v[key].toFixed(2)}</code>
                    </div>
                  ))}
                </div>
              ) : null;
            })}
          </section>
        )}
        {x.Faults?.map((f, i) => (
          <section key={i}>
            <header>
              {f.Algorithm} · #{f.Pass}
              <code>{f.At}</code>
            </header>
            <p>
              {t("Смещение в буфере (байт)", "Buffer offset (bytes)")} +
              {f.Offset}
            </p>
            <code>
              {t("Ожидалось", "Expected")} {f.Expected} →{" "}
              {t("Прочитано", "Actual")} {f.Actual}
            </code>
          </section>
        ))}
      </>
    );
  };
  return (
    <div className={theme} lang={lang}>
      <aside>
        <h2>
          <img src="/ramzes.svg" width="36" alt="" />
          <span>
            <span className="good">RAM</span>zes Tool
          </span>
        </h2>
        {pages.map((v, i) => {
          const Icon = icons[i];
          return (
            <button
              key={i}
              className={page === i ? "active" : ""}
              onClick={() => go(i)}
            >
              <Icon size={18} />
              {v}
            </button>
          );
        })}
        <footer>
          <ShieldCheck size={18} /> Windows x64 · {s.Version}
        </footer>
      </aside>
      <main>
        <header>
          <h1>{pages[page]}</h1>
          <button
            onClick={() => running && go(r.Config.Mode === "benchmark" ? 2 : 1)}
            className="live"
          >
            ● {running ? statuses.running : t("Готово к работе", "Ready")}
          </button>
        </header>
        {notice && (
          <button className="warn" onClick={() => say("")}>
            {notice} ×
          </button>
        )}
        {page === 0 && (
          <>
            <section>
              <header>
                <h3>{t("Физическая память", "Physical memory")}</h3>
                <small>{t("Последние 60 с", "Last 60 s")}</small>
              </header>
              <div className="metrics">
                {metric(t("Всего", "Total"), m.Total ? gib(m.Total) : na)}
                {metric(
                  t("Используется", "In use"),
                  m.Total ? gib(m.Total - m.Available) : na,
                )}
                {metric(
                  t("Доступно", "Available"),
                  m.Total ? gib(m.Available) : na,
                )}
                {metric(
                  t("Загрузка", "Usage"),
                  m.Total ? usage.toFixed(1) + "%" : na,
                )}
              </div>
              {chart}
              <header>
                <small>−60 s</small>
                <small>{t("Сейчас", "Now")}</small>
              </header>
            </section>
            <header>
              <h3>
                {t("Модули памяти", "Memory modules")} ·{" "}
                {modules?.length || (!modules ? "…" : na)}
              </h3>
              <button className="primary" onClick={() => go(1)}>
                {pages[1]}
                <ArrowUpRight size={16} />
              </button>
            </header>
            <div className="cards">
              {modules?.map((v, i) => (
                <section key={i}>
                  <header>
                    <MemoryStick />
                    <b>{v.Slot || na}</b>
                    <code>{v.Type || na}</code>
                  </header>
                  <h3>
                    {v.Capacity ? gib(v.Capacity) : na} · {v.Manufacturer || na}
                  </h3>
                  {[
                    [t("Модель", "Model"), v.Model],
                    ["S/N", v.Serial],
                    [t("Номинальная частота", "Rated speed"), v.Rated],
                    [
                      t("Настроенная частота", "Configured speed"),
                      v.Configured,
                    ],
                  ].map(([k, val]) => (
                    <header key={k}>
                      <small>{k}</small>
                      <code>
                        {val
                          ? typeof val === "number"
                            ? val + " (CIM)"
                            : val
                          : na}
                      </code>
                    </header>
                  ))}
                </section>
              ))}
            </div>
            {!!modules?.length && (
              <p>
                {t(
                  "Speed и ConfiguredClockSpeed приведены как в CIM. Для DDR прошивка может сообщать эффективную скорость (МТ/с) вместо частоты тактирования (МГц).",
                  "Raw CIM Speed and ConfiguredClockSpeed. DDR firmware can report effective rate (MT/s) in place of clock speed (MHz).",
                )}
              </p>
            )}
            {modules?.length === 0 && <p>CIM · {na}</p>}
          </>
        )}
        {(page === 1 || bench) && (
          <>
            {(bench || (running && r.Config.Mode === "benchmark")) &&
              r.Status &&
              (running || r.Config.Mode === "benchmark") &&
              report(r)}
            {!bench && r.Status && r.Config.Mode !== "benchmark" && (
              <Result
                t={t}
                clock={clock}
                x={r}
                stop={() => api.Stop().catch(fail)}
                history={() => go(3)}
              />
            )}
            {!bench && !running && (
              <Guide
                t={t}
                limit={limit}
                m={m}
                busy={pending}
                issue={
                  cfg.Reserve < 1024 ||
                  cfg.Reserve > 1048576 ||
                  !Number.isInteger(cfg.Reserve)
                    ? t(
                        "Проверьте резерв в настройках.",
                        "Check reserve in settings.",
                      )
                    : !limit
                      ? t(
                          "Не хватает доступной памяти для безопасного запуска.",
                          "Insufficient free memory to start safely.",
                        )
                      : ""
                }
                start={(mode) =>
                  begin({
                    ...cfg,
                    Mode: mode,
                    Guided: true,
                    MiB: 0,
                    Threads: Math.min(4, s.MaxThreads),
                    Passes: mode === "deep" ? 3 : 1,
                    FadeSeconds: 60,
                    Continuous: false,
                    Algorithms: [],
                  })
                }
              />
            )}
            {!bench && !running && (
              <button
                aria-expanded={advanced}
                className="adv"
                onClick={() => open(!advanced)}
              >
                <SlidersHorizontal size={17} />
                {t("Дополнительно", "Advanced")}
                <ChevronDown size={16} />
              </button>
            )}
            {(bench || (advanced && !running)) && (
              <form
                onSubmit={(e) => {
                  e.preventDefault();
                  begin({ ...cfg, Mode: bench ? "benchmark" : cfg.Mode });
                }}
              >
                <fieldset disabled={running || pending}>
                  <section>
                    {!bench && (
                      <>
                        <div className="tabs">
                          {Object.keys(modes)
                            .slice(0, 4)
                            .map((v) => (
                              <button
                                type="button"
                                className={v === cfg.Mode ? "active" : ""}
                                key={v}
                                onClick={() => update({ Mode: v })}
                              >
                                {modes[v]}
                              </button>
                            ))}
                        </div>
                        {custom ? (
                          <div className="cards">
                            {s.Names.map((n) => (
                              <label key={n}>
                                <input
                                  type="checkbox"
                                  checked={cfg.Algorithms.includes(n)}
                                  onChange={(e) =>
                                    update({
                                      Algorithms: e.target.checked
                                        ? [...cfg.Algorithms, n]
                                        : cfg.Algorithms.filter((v) => v !== n),
                                    })
                                  }
                                />
                                <span>
                                  {n}
                                  <small className="hint">
                                    {explanation(t, n)}
                                  </small>
                                </span>
                              </label>
                            ))}
                          </div>
                        ) : (
                          <p>
                            {cfg.Mode === "deep" ? 3 : 1} ×{" "}
                            {s.Names.slice(
                              0,
                              cfg.Mode === "quick"
                                ? 2
                                : cfg.Mode === "standard"
                                  ? 6
                                  : undefined,
                            ).join(" · ")}
                          </p>
                        )}
                      </>
                    )}
                    <div className="cards">
                      {num(
                        "MiB",
                        t("Буфер · МиБ (0 = авто)", "Buffer · MiB (0 = auto)"),
                        0,
                        limit,
                      )}
                      {num("Threads", t("Потоки", "Threads"), 1, s.MaxThreads)}
                      {bench ? (
                        <>
                          {num(
                            "BlockKiB",
                            t("Блок · КиБ", "Block · KiB"),
                            1,
                            1024,
                          )}
                          {num("Rounds", t("Замеры", "Samples"), 1, 15, 2)}
                        </>
                      ) : (
                        <>
                          {custom &&
                            !cfg.Continuous &&
                            num("Passes", t("Проходы", "Passes"), 1, 10000)}
                          {(cfg.Mode === "deep" || custom) &&
                            num("FadeSeconds", "Bit Fade · s", 1, 86400)}
                          <label>
                            <input
                              type="checkbox"
                              checked={cfg.Continuous}
                              onChange={(e) =>
                                update({ Continuous: e.target.checked })
                              }
                            />
                            {t("До остановки", "Continuous")}
                          </label>
                        </>
                      )}
                    </div>
                    <p>
                      {t("Безопасный лимит", "Safe limit")} {limit} MiB ·{" "}
                      {t("Авто", "Auto")} {Math.min(limit, 512)} MiB ·{" "}
                      {t("Резерв", "Reserve")} {cfg.Reserve} MiB
                    </p>
                    {bench && (
                      <p>
                        {t(
                          "Минимум 16 МиБ. Для сравнения с одним потоком выберите 2 и более. Суммарный кеш",
                          "Minimum 16 MiB. Choose ≥2 threads for comparison with a single thread. Combined cache",
                        )}{" "}
                        · {m.Cache ? m.Cache / 2 ** 20 + " MiB" : na}
                      </p>
                    )}
                    {!running && issue && <p className="warn">{issue}</p>}
                    <button
                      disabled={
                        !!issue ||
                        (!bench && custom && cfg.Algorithms.length === 0)
                      }
                      className="primary"
                    >
                      <Play size={16} />
                      {t("Запустить", "Start")}
                    </button>
                  </section>
                </fieldset>
              </form>
            )}
            {!bench && (
              <section className="usage">
                <header>
                  <b>{t("Использование памяти", "Memory usage")}</b>
                  <small>
                    {t(
                      "Вся система · последние 60 с",
                      "Whole system · last 60 s",
                    )}
                  </small>
                </header>
                {m.Total ? (
                  <div className="plot">
                    <div>
                      <strong>{usage.toFixed(1)}%</strong>
                      <small>
                        {t("Занято", "Used")}{" "}
                        {human((m.Total - m.Available) / 2 ** 20, t)}
                      </small>
                      <small>
                        {t("Свободно", "Available")}{" "}
                        {human(m.Available / 2 ** 20, t)}
                      </small>
                    </div>
                    {chart}
                  </div>
                ) : (
                  na
                )}
              </section>
            )}
            <p>
              {t(
                "Windows даёт проверить только часть памяти. Выбрать отдельную планку нельзя. Успешный тест не исключает неисправность.",
                "Windows allows testing only part of memory. Individual modules cannot be selected. A clean run cannot rule out hardware faults.",
              )}
            </p>
          </>
        )}
        {page === 3 && (
          <>
            {list.length ? (
              <header>
                <select value={id} onChange={(e) => select(e.target.value)}>
                  {list.map((v) => (
                    <option key={v} value={v}>
                      {new Date(Number(v.split(".")[0]) / 1e6).toLocaleString(
                        lang,
                      )}
                    </option>
                  ))}
                </select>
                {["json", "csv"].map((fmt) => (
                  <button
                    key={fmt}
                    onClick={() => api.Export(id, fmt).then(say).catch(fail)}
                  >
                    <Download size={16} />
                    {fmt.toUpperCase()}
                  </button>
                ))}
              </header>
            ) : (
              <p>{t("История пуста", "No runs yet")}</p>
            )}
            {detail && report(detail)}
          </>
        )}
        {page === 5 && (
          <>
            <section className="about">
              <img src="/ramzes.svg" width="108" alt="" />
              <h2>
                <span>
                  <span className="good">RAM</span>zes Tool
                </span>
              </h2>
              <code>{s.Version} · Windows 10 / 11 x64</code>
              <p>
                {t(
                  "Проверяет стабильность оперативной памяти и измеряет скорость и задержку доступа. Для работы не нужен интернет.",
                  "Tests RAM stability and measures memory bandwidth and latency. Works offline.",
                )}
              </p>
              <div className="credit">{s.Credit}</div>
            </section>
            <section>
              <h3>{t("Что проверяет утилита", "What gets tested")}</h3>
              <p>
                {t(
                  "Программа записывает данные в выделенную Windows память и сверяет их после чтения. Выбрать конкретную планку нельзя. Если ошибки повторяются, сохраните отчёт и проверьте модули отдельно.",
                  "The app writes patterns to memory allocated by Windows and reads them back. It cannot select an individual module. If errors recur, save the report and test the modules separately.",
                )}
              </p>
              <button onClick={() => go(3)}>
                <History size={17} />
                {t("Открыть историю", "Open history")}
              </button>
            </section>
          </>
        )}
        {page === 4 && (
          <section>
            <h3>{t("Оформление", "Appearance")}</h3>
            <div className="tabs">
              {["dark", "light"].map((v) => (
                <button
                  key={v}
                  className={theme === v ? "active" : ""}
                  onClick={() => {
                    color(v);
                    localStorage.theme = v;
                  }}
                >
                  {v === "dark" ? <Moon /> : <Sun />}
                  {v === "dark" ? t("Тёмная", "Dark") : t("Светлая", "Light")}
                </button>
              ))}
            </div>
            <h3>{t("Язык", "Language")}</h3>
            <div className="tabs">
              {["ru", "en"].map((v) => (
                <button
                  key={v}
                  className={lang === v ? "active" : ""}
                  onClick={() => {
                    language(v);
                    localStorage.lang = v;
                  }}
                >
                  {v === "ru" ? "Русский" : "English"}
                </button>
              ))}
            </div>
            <h3>{t("Защита памяти", "Memory safety")}</h3>
            {num(
              "Reserve",
              t("Резерв ОС · МиБ", "OS reserve · MiB"),
              1024,
              1048576,
            )}
            <p>
              {t(
                "Для новых запусков. Лимит 60%, минимум 1024 МиБ резерва. При нехватке памяти тест остановится автоматически.",
                "Applies to new runs. 60% cap, minimum 1024 MiB reserve. Low memory automatically stops the test.",
              )}
            </p>
          </section>
        )}
      </main>
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
