import React, { useState } from "react";
import { Repeat2, Save, Trash2 } from "lucide-react";
import type { Config, Run } from "./main";
import type { T } from "./checks";
import { human } from "./guided";

type Preset = {
  name: string;
  settings: Pick<
    Config,
    | "Algorithms"
    | "MiB"
    | "Threads"
    | "Passes"
    | "Continuous"
    | "FadeSeconds"
    | "StopOnError"
  >;
};
const key = "ramzes.presets.v1";
function readPresets(): Preset[] {
  try {
    const items = JSON.parse(localStorage.getItem(key) ?? "[]");
    if (Array.isArray(items))
      return items.filter(
        (p) =>
          typeof p?.name === "string" && Array.isArray(p?.settings?.Algorithms),
      );
  } catch {
    /* Ignore unavailable local storage until the user attempts to save. */
  }
  return [];
}

export function Presets({
  cfg,
  names,
  t,
  apply,
}: {
  cfg: Config;
  names: string[];
  t: T;
  apply: (settings: Partial<Config>) => void;
}) {
  const [saved, setSaved] = useState(readPresets);
  const [name, rename] = useState("");
  const [selected, select] = useState("");
  const [notice, say] = useState("");
  const [confirm, ask] = useState(false);
  const chosen = saved.find((p) => p.name === selected);
  function persist(next: Preset[]) {
    try {
      localStorage.setItem(key, JSON.stringify(next));
      setSaved(next);
      return true;
    } catch {
      say(
        t(
          "Не удалось сохранить наборы на этом компьютере.",
          "Could not save presets on this computer.",
        ),
      );
      return false;
    }
  }
  function save() {
    const label = name.trim();
    if (!label || !cfg.Algorithms.length) return;
    if (saved.some((p) => p.name === label)) {
      say(
        t(
          "Это имя занято. Выберите другое.",
          "That name is taken. Choose another.",
        ),
      );
      return;
    }
    const {
      Algorithms,
      MiB,
      Threads,
      Passes,
      Continuous,
      FadeSeconds,
      StopOnError,
    } = cfg;
    if (
      persist([
        ...saved,
        {
          name: label,
          settings: {
            Algorithms,
            MiB,
            Threads,
            Passes,
            Continuous,
            FadeSeconds,
            StopOnError,
          },
        },
      ])
    ) {
      select(label);
      rename("");
      ask(false);
      say(t("Набор сохранён.", "Preset saved."));
    }
  }
  return (
    <div className="presets">
      <b>{t("Мои наборы", "My presets")}</b>
      {saved.length > 0 && (
        <div className="tools">
          <select
            aria-label={t("Сохранённые наборы", "Saved presets")}
            value={selected}
            onChange={(e) => {
              select(e.target.value);
              say("");
              ask(false);
            }}
          >
            <option value="">{t("Выберите набор", "Select a preset")}</option>
            {saved.map((p) => (
              <option key={p.name}>{p.name}</option>
            ))}
          </select>
          <button
            type="button"
            disabled={!chosen}
            onClick={() => {
              if (!chosen) return;
              const {
                Algorithms,
                MiB,
                Threads,
                Passes,
                Continuous,
                FadeSeconds,
                StopOnError,
              } = chosen.settings;
              if (Algorithms.some((n) => !names.includes(n))) {
                say(
                  t(
                    "В наборе есть недоступная проверка.",
                    "A check in this preset is unavailable.",
                  ),
                );
                return;
              }
              apply({
                Algorithms,
                MiB,
                Threads,
                Passes,
                Continuous,
                FadeSeconds,
                StopOnError: !!StopOnError,
              });
              ask(false);
              say(
                t(
                  "Настройки применены. Проверьте параметры перед запуском.",
                  "Preset applied. Review settings before starting.",
                ),
              );
            }}
          >
            {t("Применить", "Apply")}
          </button>
          <button
            type="button"
            disabled={!chosen}
            className={confirm ? "bad" : ""}
            onClick={() => {
              if (!confirm) {
                ask(true);
                return;
              }
              if (persist(saved.filter((p) => p.name !== selected))) {
                select("");
                ask(false);
                say(t("Набор удалён.", "Preset deleted."));
              }
            }}
          >
            <Trash2 size={15} />
            {confirm
              ? t("Подтвердить удаление", "Confirm deletion")
              : t("Удалить", "Delete")}
          </button>
          {confirm && (
            <button type="button" onClick={() => ask(false)}>
              {t("Отмена", "Cancel")}
            </button>
          )}
        </div>
      )}
      <div className="tools">
        <input
          type="text"
          aria-label={t("Название набора", "Preset name")}
          placeholder={t("Название набора", "Preset name")}
          maxLength={48}
          value={name}
          onChange={(e) => {
            rename(e.target.value);
            say("");
            ask(false);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              if (e.currentTarget.form?.reportValidity()) save();
            }
          }}
        />
        <button
          type="button"
          disabled={!name.trim() || !cfg.Algorithms.length}
          onClick={(e) => {
            if (e.currentTarget.form?.reportValidity()) save();
          }}
        >
          <Save size={15} />
          {t("Сохранить набор", "Save preset")}
        </button>
      </div>
      <small role="status">
        {notice ||
          t(
            "Наборы хранятся на этом компьютере. Резерв памяти берётся из настроек.",
            "Saved locally. The current memory reserve always applies.",
          )}
      </small>
    </div>
  );
}

export function Retest({
  x,
  id,
  names,
  limit,
  maxThreads,
  reserve,
  busy,
  t,
  begin,
}: {
  x: Run;
  id: string;
  names: string[];
  limit: number;
  maxThreads: number;
  reserve: number;
  busy: boolean;
  t: T;
  begin: (config: Config) => void;
}) {
  const [passes, repeat] = useState(3);
  const [stop, setStop] = useState(false);
  const [auto, setAuto] = useState(false);
  const checks = [...new Set((x.Faults || []).map((f) => f.Algorithm))];
  if (!checks.length || x.Config.Mode === "benchmark") return null;
  const mib = x.Config.MiB;
  const threads = Math.max(1, Math.min(maxThreads, x.Config.Threads));
  const tooLarge = !auto && (!mib || mib > limit);
  const unknown = checks.some((n) => !names.includes(n));
  const invalidReserve =
    !Number.isInteger(reserve) || reserve < 1024 || reserve > 1048576;
  const fade = x.Config.FadeSeconds || 60;
  const issue = unknown
    ? t("Одна из проверок недоступна.", "A check is unavailable.")
    : invalidReserve
      ? t(
          "Проверьте резерв в настройках.",
          "Check the memory reserve in Settings.",
        )
      : !limit
        ? t("Недостаточно свободной памяти.", "Insufficient free memory.")
        : tooLarge
          ? t(
              "Прежний объём недоступен. Выберите автоматический объём.",
              "Original size unavailable. Choose automatic sizing.",
            )
          : "";
  return (
    <section className="retest">
      <header>
        <h3>
          <Repeat2 size={18} />
          {t("Повторить проверки с ошибками", "Retest failed checks")}
        </h3>
        <small>
          {t("Потоки", "Threads")} · {threads}
        </small>
      </header>
      <p>{checks.join(" · ")}</p>
      <div className="tools">
        <label>
          {t("Объём", "Buffer")}
          <select
            value={auto ? "auto" : "original"}
            onChange={(e) => setAuto(e.target.value === "auto")}
          >
            <option value="original">{human(mib, t)}</option>
            <option value="auto">
              {t("Авто", "Auto")} ≈ {human(Math.min(512, limit), t)}
            </option>
          </select>
        </label>
        <label>
          {t("Проходы", "Passes")}
          <select
            value={passes}
            onChange={(e) => repeat(Number(e.target.value))}
          >
            {[1, 3, 5, 10].map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
        </label>
        <label>
          <input
            type="checkbox"
            checked={stop}
            onChange={(e) => setStop(e.target.checked)}
          />
          {t("До первой ошибки", "Stop on first error")}
        </label>
      </div>
      <p>
        {t(
          "Повторяются выбранные алгоритмы. Windows может выделить другие физические страницы.",
          "The same checks run again. Windows may allocate different physical pages.",
        )}{" "}
        {checks.includes("Bit Fade") &&
          t(
            `Паузы Bit Fade — ${2 * passes * fade} с.`,
            `Bit Fade waits total ${2 * passes * fade} s.`,
          )}
      </p>
      {issue && <p className="warn">{issue}</p>}
      <button
        type="button"
        className="primary"
        disabled={busy || !!issue}
        onClick={() =>
          begin({
            Mode: "custom",
            Algorithms: checks,
            Passes: passes,
            Guided: false,
            Continuous: false,
            StopOnError: stop,
            RetestOf: id,
            MiB: auto ? 0 : mib,
            Threads: threads,
            Reserve: reserve,
            FadeSeconds: fade,
            BlockKiB: 64,
            Rounds: 3,
          })
        }
      >
        <Repeat2 size={16} />
        {t("Запустить повторно", "Run retest")}
      </button>
    </section>
  );
}
