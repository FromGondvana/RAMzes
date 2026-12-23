import { Zap, ShieldCheck, Layers3, Play } from "lucide-react";
import type { State } from "./main";
import type { T } from "./checks";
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
