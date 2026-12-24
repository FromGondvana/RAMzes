import { History, Gauge, ShieldQuestion } from "lucide-react";
import type { State } from "./main";

declare global {
  interface Window {
    runtime?: { BrowserOpenURL(url: string): void };
  }
}

function openContact(event: React.MouseEvent<HTMLAnchorElement>) {
  if (!window.runtime) return;
  event.preventDefault();
  window.runtime.BrowserOpenURL(event.currentTarget.href);
}

export type T = (ru: string, en: string) => string;

function check(t: T, name: string) {
  const items: Record<string, [string, string]> = {
    "Address Pattern": [
      t("Адреса памяти", "Memory locations"),
      t(
        "У каждого участка памяти своё значение. Проверяем, что по каждому адресу читается именно оно.",
        "Write a distinct value to each location and check that each one returns its own value.",
      ),
    ],
    "Checkerboard Pattern": [
      t("Чередование битов", "Alternating bits"),
      t(
        "Чередуем нули и единицы, затем меняем их местами. Сверяем оба рисунка.",
        "Alternate zeros and ones, then swap them and verify both patterns.",
      ),
    ],
    "Random Data Pattern": [
      t("Случайные данные", "Random patterns"),
      t(
        "Заполняем память псевдослучайными числами. При чтении вычисляем их заново и сравниваем.",
        "Write pseudorandom numbers, then generate them again to check the stored values.",
      ),
    ],
    "Moving Inversions": [
      t("Смена значений", "Reversing values"),
      t(
        "Идём от начала к концу, заменяя нули единицами, затем обратно. Перед каждой заменой проверяем данные.",
        "Replace zeros with ones going forward and reverse the change going back. Check the data before each change.",
      ),
    ],
    "Block Move": [
      t("Копирование блоков", "Copying blocks"),
      t(
        "Копируем блоки в другую часть памяти. Проверяем, сохранились ли данные в оригинале и в копии.",
        "Copy data to another area of memory and check both the original and the copy.",
      ),
    ],
    "Modulo Pattern": [
      t("Запись с интервалом", "Spaced writes"),
      t(
        "Ставим метки через равные интервалы. Заполняем промежутки нулями и проверяем, сохранились ли метки.",
        "Mark every twentieth word, write zeros to the rest and check that the marks remain intact.",
      ),
    ],
    "Walking Ones": [
      t("Одна единица", "Single set bit"),
      t(
        "По очереди ставим единицу в каждую из 64 позиций и проверяем, что остальные биты остаются нулями.",
        "Set each of 64 bits in turn and check that the others stay at zero.",
      ),
    ],
    "Walking Zeros": [
      t("Один ноль", "Single cleared bit"),
      t(
        "По очереди ставим ноль в каждую из 64 позиций и проверяем, что остальные биты остаются единицами.",
        "Clear each of 64 bits in turn and check that the others stay at one.",
      ),
    ],
    "March C-": [
      t("Проверка переходов", "Transition test"),
      t(
        "Читаем и меняем каждое слово в прямом и обратном порядке. В конце проверяем, что везде остались нули.",
        "Read and invert each word in ascending and descending order. Finish by checking for zeros throughout.",
      ),
    ],
    "Bit Fade": [
      t("Хранение данных", "Data retention"),
      t(
        "Заполняем память нулями и читаем после паузы. Повторяем с единицами.",
        "Fill memory with zeros and read it after a pause. Repeat with ones.",
      ),
    ],
  };
  return items[name] || [name, ""];
}

export function explanation(t: T, name: string) {
  return check(t, name)[1];
}

export function Checks({ names, t }: { names: string[]; t: T }) {
  return (
    <dl className="checks">
      {names.map((name) => {
        const [title, text] = check(t, name);
        return (
          <div key={name}>
            <dt>
              {title}
              {title !== name && <small>{name}</small>}
            </dt>
            <dd>{text}</dd>
          </div>
        );
      })}
    </dl>
  );
}

export function About({
  s,
  t,
  history,
}: {
  s: State;
  t: T;
  history: () => void;
}) {
  const groups = [
    [
      t("Быстрая", "Quick"),
      t(
        "2 проверки · 1 проход · до 512 МиБ",
        "2 checks · 1 pass · up to 512 MiB",
      ),
      s.Names.slice(0, 2),
    ],
    [
      t("Тщательная", "Thorough"),
      t(
        "2 базовые проверки и ещё 4 · 1 проход",
        "2 basic checks plus 4 more · 1 pass",
      ),
      s.Names.slice(2, 6),
    ],
    [
      t("Длительная", "Extended"),
      t(
        "6 предыдущих и ещё 4 · 3 прохода · 6 минут пауз",
        "Previous 6 plus 4 more · 3 passes · 6 minutes of waits",
      ),
      s.Names.slice(6),
    ],
  ] as const;
  return (
    <>
      <section className="about">
        <h2>
          <img
            src="/branding/RAMzes-banner.svg"
            width="1800"
            height="540"
            alt="RAMzes"
          />
        </h2>
        <div className="about-info">
          <div className="about-meta">
            <small>{s.Credit}</small>
            <small>{s.Version} · Windows 10 / 11 x64</small>
          </div>
          <div className="feedback">
            <span>{t("Обратная связь", "Feedback")}</span>
            <a href="https://t.me/Olgardd" onClick={openContact}>
              Telegram @Olgardd
            </a>
            <a href="mailto:KosenkoOleg.dev@gmail.com" onClick={openContact}>
              KosenkoOleg.dev@gmail.com
            </a>
          </div>
        </div>
      </section>
      <section className="catalog">
        <h3>{t("Как RAMzes проверяет память", "How RAMzes tests memory")}</h3>
        <p>
          {t(
            "Программа записывает данные в память, которую выделила Windows, и читает их обратно. Если хотя бы один бит изменился, RAMzes записывает ошибку в отчёт.",
            "RAMzes writes data to memory allocated by Windows and reads it back. If even one bit changes, RAMzes records a mismatch in the report.",
          )}
        </p>
        {groups.map(([title, subtitle, names]) => (
          <div key={title}>
            <header>
              <b>{title}</b>
              <small>{subtitle}</small>
            </header>
            <Checks names={names} t={t} />
          </div>
        ))}
        <p>
          {t(
            "Один проход включает весь выбранный набор. В длительной проверке на каждом проходе есть две паузы по минуте. В это время программу можно остановить.",
            "One pass runs the entire selected set. Each Extended pass includes two one-minute waits. You can stop the test during a wait.",
          )}
        </p>
      </section>
      <section className="reference">
        <h3>
          <Gauge size={19} />
          {t("Что измеряет «Производительность»", "What Benchmark measures")}
        </h3>
        <p>
          {t(
            "Чтение, запись, копирование и чтение в случайном порядке показывают, сколько данных передаётся за секунду. Задержка показывает, сколько времени занимает чтение, когда адрес следующего значения зависит от предыдущего. Эти измерения не выявляют ошибки памяти.",
            "Read, write, copy and random read measure data transferred per second. Latency measures the time per read when each read determines the next address. These measurements do not detect memory errors.",
          )}
        </p>
        <h3>
          <ShieldQuestion size={19} />
          {t("Как понять результат", "Interpreting the result")}
        </h3>
        <p>
          {t(
            "Windows выделяет только часть памяти. Даже если все значения совпали, ошибка может проявиться в другом участке или при другой нагрузке. По месту ошибки в отчёте нельзя определить планку.",
            "Windows only makes part of RAM available. Even when all values match, a different area or workload may reveal a fault. An error location in the report cannot identify a module.",
          )}
        </p>
        <p>
          {t(
            "Если данные не совпали, сохраните отчёт и повторите проверку. Если ошибка повторится, проверьте память с загрузочного носителя. Отчёты хранятся на этом компьютере, интернет для работы не нужен.",
            "If data differs, save the report and repeat the test. If the error recurs, run a bootable memory test. Reports stay on this computer and the app works offline.",
          )}
        </p>
        <button onClick={history}>
          <History size={17} />
          {t("Открыть историю", "Open history")}
        </button>
      </section>
    </>
  );
}
