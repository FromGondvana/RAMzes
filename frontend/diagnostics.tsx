import React, { useEffect, useState } from "react";
import type { Run } from "./main";
import type { T } from "./checks";
type Fault = NonNullable<Run["Faults"]>[number];

export function Bits({
  f,
  t,
  showGrid = false,
}: {
  f: Fault;
  t: T;
  showGrid?: boolean;
}) {
  const c = f.Changes;
  if (!c) return null;
  const n = c.ZeroToOne.length + c.OneToZero.length;
  return (
    <div className="bitDetails">
      <b>
        {t("Изменено битов", "Changed bits")} · {n}
      </b>
      <code>XOR {c.XOR}</code>
      {[c.ZeroToOne, c.OneToZero].map(
        (bits, i) =>
          bits.length > 0 && (
            <span key={i}>
              {i ? "1 → 0" : "0 → 1"} · {t("Позиции", "Positions")}{" "}
              {bits.join(", ")}
            </span>
          ),
      )}
      {showGrid && (
        <div className="bitGrid" aria-hidden="true">
          <div className="bits">
            {Array.from({ length: 64 }, (_, i) => {
              const bit = 63 - i;
              const direction = c.ZeroToOne.includes(bit)
                ? "0 → 1"
                : c.OneToZero.includes(bit)
                  ? "1 → 0"
                  : "";
              return (
                <i
                  key={bit}
                  className={direction ? "flip" : undefined}
                  title={
                    t("Бит ", "Bit ") +
                    bit +
                    (direction ? " · " + direction : "")
                  }
                />
              );
            })}
          </div>
          <small>
            {t(
              "Верхний ряд — биты 63–32, нижний — 31–0.",
              "Top row · bits 63–32. Bottom row · bits 31–0.",
            )}
          </small>
        </div>
      )}
      {f.Rereads && (
        <span>
          {t(
            "Повторные чтения с расхождением",
            "Immediate rereads differing from expected",
          )}{" "}
          · {f.Rereads.filter((v) => v !== f.Expected).length} /{" "}
          {f.Rereads.length}
        </span>
      )}
    </div>
  );
}

export function FaultMap({ x, t }: { x: Run; t: T }) {
  const size = x.Config.MiB * 2 ** 20;
  const faults = x.Faults || [];
  if (!faults.length || !size) return null;
  const bins = Array<number>(32).fill(0);
  const byTest = new Map<string, number>();
  const offsets = new Set<number>();
  for (const f of faults) {
    if (f.Offset >= 0 && f.Offset < size)
      bins[Math.floor((f.Offset / size) * bins.length)]++;
    byTest.set(f.Algorithm, (byTest.get(f.Algorithm) ?? 0) + 1);
    offsets.add(f.Offset);
  }
  const max = Math.max(...bins, 1);
  return (
    <div className="faultMap">
      <header>
        <b>{t("Карта ошибок", "Mismatch map")}</b>
        <small>
          {t("Разных смещений", "Distinct offsets")} · {offsets.size}
        </small>
      </header>
      <div
        className="bins"
        role="list"
        aria-label={t("Участки буфера", "Buffer ranges")}
      >
        {bins.map((n, i) => {
          const label = `${(i * size) / 32}–${((i + 1) * size) / 32 - 1} B · ${t("Ошибок", "Mismatches")} ${n}`;
          return (
            <span
              key={i}
              role="listitem"
              aria-label={label}
              title={label}
              style={
                n
                  ? { background: "var(--bad)", opacity: 0.6 + (0.4 * n) / max }
                  : undefined
              }
            >
              {n > 0 ? "•" : ""}
            </span>
          );
        })}
      </div>
      <header>
        <small>0</small>
        <small>
          {x.Config.MiB} {t("МиБ", "MiB")}
        </small>
      </header>
      <p>
        {t(
          "Выделенный буфер разделён на 32 участка. Смещения нельзя привязать к конкретной планке. Биты нумеруются от 0 до 63, начиная с младшего.",
          "The buffer is divided into 32 ranges. Offsets cannot identify a DIMM. Bit positions run from 0 to 63, least significant first.",
        )}
      </p>
      <p>{Array.from(byTest, ([name, n]) => name + " × " + n).join(" · ")}</p>
    </div>
  );
}

function outcome(r: Run, t: T) {
  const labels: Record<string, string> = {
    partial: t("Промежуточный", "Partial"),
    completed: t("Завершён", "Completed"),
    cancelled: t("Остановлен", "Stopped"),
    failed: t("Сбой", "Failed"),
    errors: t("Ошибки", "Errors"),
  };
  return labels[r.Status] || r.Status;
}

export function Compare({
  x,
  id,
  ids,
  t,
  load,
}: {
  x: Run;
  id: string;
  ids: string[];
  t: T;
  load: (id: string) => Promise<Run>;
}) {
  const [base, setBase] = useState(() =>
    x.Config.RetestOf &&
    x.Config.RetestOf !== id &&
    ids.includes(x.Config.RetestOf)
      ? x.Config.RetestOf
      : "",
  );
  const [other, setOther] = useState<Run>();
  const [error, setError] = useState("");
  useEffect(() => {
    let active = true;
    setOther(undefined);
    setError("");
    if (base)
      load(base)
        .then((r) => {
          if (active) setOther(r);
        })
        .catch((e) => {
          if (active) setError(String(e));
        });
    return () => {
      active = false;
    };
  }, [base, load]);
  const candidates = ids.filter((v) => v !== id);
  if (!candidates.length) return null;
  const isBench = x.Config.Mode === "benchmark";
  const rows: [string, string | number, string | number][] = [];
  if (other) {
    const a = other.Config,
      b = x.Config;
    rows.push(
      [t("Режим", "Mode"), a.Mode, b.Mode],
      [t("Статус", "Status"), outcome(other, t), outcome(x, t)],
      [t("Объём, МиБ", "Size, MiB"), a.MiB, b.MiB],
      [t("Потоки", "Threads"), a.Threads, b.Threads],
      [t("Проходы", "Passes"), other.Pass || "—", x.Pass || "—"],
      [
        t("Выполнено этапов", "Completed steps"),
        other.Done + "/" + other.Steps,
        x.Done + "/" + x.Steps,
      ],
      [
        t("Время, с", "Duration, s"),
        other.Seconds.toFixed(2),
        x.Seconds.toFixed(2),
      ],
    );
    if (!isBench && a.Mode !== "benchmark") {
      rows.push([t("Ошибки данных", "Mismatches"), other.Errors, x.Errors]);
      const count = (r: Run, name: string) =>
        r.Faults?.filter((f) => f.Algorithm === name).length ?? 0;
      for (const name of new Set(
        [...(other.Faults || []), ...(x.Faults || [])].map((f) => f.Algorithm),
      )) {
        rows.push([
          name,
          a.Algorithms?.includes(name) ? count(other, name) : "—",
          b.Algorithms?.includes(name) ? count(x, name) : "—",
        ]);
      }
    } else if (isBench && a.Mode === "benchmark") {
      for (const result of x.Results || []) {
        const prev = other.Results?.find(
          (v) =>
            v.Operation === result.Operation && v.Threads === result.Threads,
        );
        if (prev)
          rows.push([
            `${result.Operation} × ${result.Threads} · ${result.NS ? "ns" : "GB/s"}`,
            (prev.NS || prev.GBs).toFixed(2),
            (result.NS || result.GBs).toFixed(2),
          ]);
      }
    }
  }
  return (
    <section className="compare">
      <label>
        {t("Сравнить с запуском", "Compare with")}
        <select value={base} onChange={(e) => setBase(e.target.value)}>
          <option value="">{t("Выберите дату", "Select a run")}</option>
          {candidates.map((v) => (
            <option key={v} value={v}>
              {new Date(Number(v.split(".")[0]) / 1e6).toLocaleString(
                t("ru", "en"),
              )}
              {v.endsWith(".partial.json")
                ? t(" · неполный", " · partial")
                : ""}
            </option>
          ))}
        </select>
      </label>
      {base && base === x.Config.RetestOf && (
        <p className="good">
          {t(
            "Для сравнения выбран исходный отчёт.",
            "The original report is selected for comparison.",
          )}
        </p>
      )}
      {error && <p className="warn">{error}</p>}
      {other && (
        <>
          <table>
            <thead>
              <tr>
                <th>{t("Показатель", "Metric")}</th>
                <th>{t("Для сравнения", "Reference")}</th>
                <th>{t("Открытый отчёт", "Open report")}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map(([k, a, b]) => (
                <tr key={k}>
                  <th scope="row">{k}</th>
                  <td>{a}</td>
                  <td>{b}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p>
            {t(
              "Сравнивайте завершённые запуски при одинаковых настройках и нагрузке. Смещения в разных запусках могут соответствовать разным физическим адресам.",
              "Compare completed runs using the same settings and load. Offsets across runs can refer to different physical addresses.",
            )}
          </p>
        </>
      )}
    </section>
  );
}
