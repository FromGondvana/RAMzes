// All values here are simulated. No firmware or Desktop APIs.
const $ = (q) => document.querySelector(q),
  ic = (n) => icons[n] || "";
let en = false,
  page = 1,
  preset = 1,
  selected = -1,
  passes = 1,
  auto = false,
  failfast = false,
  paused = false,
  elapsed = 872,
  done = 168,
  running = true,
  remaining = 10;
const t = (ru, eng) => (en ? eng : ru),
  gi = () => t("ГиБ", "GiB"),
  mi = () => t("МиБ", "MiB");
const names = () => [
  t("Быстрая", "Quick"),
  t("Тщательная", "Thorough"),
  t("Длительная", "Extended"),
];
const algorithms = [
  "Address Pattern",
  "Checkerboard Pattern",
  "Random Data Pattern",
  "Moving Inversions",
  "Block Move",
  "Modulo Pattern",
  "Walking Ones",
  "Walking Zeros",
  "Bit Fade",
  "March C-",
];
const counts = [2, 6, 10],
  errAt = 75,
  addr = "0x000000025A7000C0",
  expected = "0000000000000000",
  actual = "0000000002000000";
const alg = () => algorithms[Math.min(5, counts[preset] - 1)],
  errTime = "00:11:06";
const pad = (n) => String(n).padStart(2, "0"),
  clock = (s) =>
    [Math.floor(s / 3600), Math.floor((s % 3600) / 60), s % 60]
      .map(pad)
      .join(":");
const fmt = (n) =>
  n.toLocaleString(en ? "en-US" : "ru-RU", { maximumFractionDigits: 2 });
const hex = (n) => "0x" + n.toString(16).padStart(16, "0").toUpperCase();
const subtitle = () => names()[preset] + t(" проверка", " test");
function nav() {
  document.documentElement.lang = en ? "en" : "ru";
  $("nav").innerHTML = [
    ["SlidersHorizontal", t("Выбор теста", "Test setup")],
    ["Activity", t("Диагностика", "Diagnostics")],
    ["FileText", t("Отчёт", "Report")],
  ]
    .map(
      ([icon, label], i) =>
        '<button onclick="go(' +
        i +
        ')" ' +
        (page === i ? 'aria-current="page" class="active"' : "") +
        ">" +
        ic(icon) +
        label +
        "<kbd>" +
        (i + 1) +
        "</kbd></button>",
    )
    .join("");
  $(".hardware").innerHTML =
    '<div class="overline">' +
    t("Система", "System") +
    "</div>" +
    [
      [
        "Cpu",
        t("Процессор", "Processor"),
        "AMD Ryzen 7 7800X3D",
        t("8 ядер · 16 потоков", "8 cores · 16 threads"),
      ],
      [
        "CircuitBoard",
        t("Системная плата", "Motherboard"),
        "MSI MAG B650 Tomahawk",
        "UEFI · 7D75v1J",
      ],
      [
        "MemoryStick",
        t("Оперативная память", "Memory"),
        "32 " + gi() + " · DDR5",
        t("2 × 16 ГиБ · 6000 МТ/с", "2 × 16 GiB · 6000 MT/s"),
      ],
      [
        "Layers3",
        t("Доступно для теста", "Testable memory"),
        "31 " + gi(),
        t("1 ГиБ зарезервирован", "1 GiB reserved"),
      ],
    ]
      .map(
        ([i, k, v, s]) =>
          '<div class="hw"><div class="row">' +
          ic(i) +
          k +
          "</div><b>" +
          v +
          "</b><small>" +
          s +
          "</small></div>",
      )
      .join("");
  $("#lang").innerHTML =
    ic("Globe") + t("Русский", "English") + ic("ArrowLeftRight");
}
function heading(title, sub) {
  return (
    '<div class="top between"><div><div class="overline">' +
    sub +
    "</div><h1>" +
    title +
    '</h1></div><div class="demo row">' +
    ic("Eye") +
    t("Макет · демоданные", "Mockup · sample data") +
    "</div></div>"
  );
}
function stats(items) {
  return (
    '<div class="stats">' +
    items
      .map(
        ([i, k, v, c]) =>
          '<div class="stat"><div class="statlabel">' +
          ic(i) +
          k +
          '</div><strong class="' +
          (c || "") +
          '">' +
          v +
          "</strong></div>",
      )
      .join("") +
    "</div>"
  );
}
function key(k, label, code) {
  return (
    '<button onclick="' + code + '"><kbd>' + k + "</kbd>" + label + "</button>"
  );
}
function button(label, i, code, css = "primary") {
  return (
    '<button class="' +
    css +
    '" onclick="' +
    code +
    '">' +
    ic(i) +
    label +
    "</button>"
  );
}
function footer(keys, actions) {
  return (
    '<div class="footer"><div class="shortcuts">' +
    keys +
    '</div><div class="cluster">' +
    actions +
    "</div></div>"
  );
}
function toggle(k, on, label) {
  return (
    '<button class="switch ' +
    (on ? "on" : "") +
    '" role="switch" aria-label="' +
    label +
    '" aria-checked="' +
    on +
    '" onclick="' +
    k +
    "=!" +
    k +
    ';remaining=10;render()"></button>'
  );
}
function setup() {
  let cards = names()
    .map(
      (n, i) =>
        '<button class="preset ' +
        (i === preset ? "selected" : "") +
        '" onclick="choose(' +
        i +
        ')" aria-pressed="' +
        (i === preset) +
        '"><div class="between"><div style="color:' +
        ["var(--quick)", "var(--accent)", "var(--deep)"][i] +
        '">' +
        ic(["Zap", "ShieldCheck", "Layers3"][i]) +
        '</div><span class="radio"></span></div><b>' +
        n +
        '</b><span class="muted">' +
        [
          t(
            "Для первой проверки и поиска явных ошибок.",
            "A short first check for obvious mismatches.",
          ),
          t(
            "Для проверки новых модулей или настроек памяти.",
            "Check newly installed modules or changed settings.",
          ),
          t(
            "Для редких сбоев. Включает Bit Fade и March C-.",
            "For intermittent faults. Includes Bit Fade and March C-.",
          ),
        ][i] +
        '</span><span class="meta">' +
        [
          t("2 алгоритма", "2 algorithms"),
          t("6 алгоритмов", "6 algorithms"),
          t("10 алгоритмов", "10 algorithms"),
        ][i] +
        " · " +
        (i === preset ? passes : i === 2 ? 3 : 1) +
        " " +
        ((i === preset ? passes : i === 2 ? 3 : 1) === 1
          ? t("проход", "pass")
          : t("прохода", "passes")) +
        "</span></button>",
    )
    .join("");
  let settings = t("Параметры запуска", "Run settings"),
    s1 = t("До первой ошибки", "Stop on first error"),
    s2 = t("Автозапуск через 10 с", "Start after 10 s");
  return (
    heading(
      t("Выбор проверки", "Choose a test"),
      t("Проверка памяти", "Memory test"),
    ) +
    '<div class="content"><div class="presets">' +
    cards +
    '</div><div class="panel setup"><div><h2 class="heading row">' +
    ic("SlidersHorizontal") +
    settings +
    '</h2><div class="setting">' +
    t("Объём памяти", "Memory size") +
    "<b>31 " +
    gi() +
    '</b></div><label class="setting">' +
    t("Число проходов", "Passes") +
    '<select onchange="passes=+this.value;remaining=10;render()">' +
    [1, 2, 3, 4]
      .map(
        (n) =>
          "<option " + (passes === n ? "selected" : "") + ">" + n + "</option>",
      )
      .join("") +
    '</select></label><div class="setting">' +
    s1 +
    toggle("failfast", failfast, s1) +
    '</div><div class="setting">' +
    s2 +
    toggle("auto", auto, s2) +
    '</div></div><div><h2 class="heading row">' +
    ic("Layers3") +
    t("Порядок проверок", "Test sequence") +
    '</h2><div class="list">' +
    algorithms
      .slice(0, counts[preset])
      .map((n, i) => "<span><i>" + pad(i + 1) + "</i>" + n + "</span>")
      .join("") +
    '</div></div></div><div class="info">' +
    ic("Info") +
    t(
      "Это интерактивный макет. При запуске вы увидите пример диагностики. Реальная проверка памяти не проводится.",
      "Interactive mockup. Start opens a simulated diagnostic session. No RAM is tested.",
    ) +
    "</div></div>" +
    footer(
      key("← →", t("Выбор режима", "Choose preset"), "choose((preset+1)%3)") +
        key("Enter", t("Запуск", "Start"), "start()"),
      button(
        t("Запустить проверку", "Start test") +
          (auto ? " · " + remaining + " " + t("с", "s") : ""),
        "Play",
        "start()",
      ),
    )
  );
}
function state(i) {
  return i === 0 || (i >= 25 && i < 32)
    ? 4
    : i === errAt
      ? 3
      : i < done + 8
        ? 0
        : i < Math.min(done + 12, 256)
          ? 1
          : 2;
}
function legend() {
  return [
    t("Проверено", "Checked"),
    t("В работе", "Active"),
    t("Ожидает", "Pending"),
    t("Ошибка", "Mismatch"),
    t("Резерв", "Reserved"),
  ];
}
const classes = ["ok", "live", "wait", "fault", "reserved"];
function map() {
  let labels = legend(),
    cells = "",
    axis = "";
  for (let i = 0; i < 256; i++) {
    let k = state(i),
      txt =
        labels[k] +
        " · " +
        hex(i * 2 ** 27) +
        " – " +
        hex((i + 1) * 2 ** 27 - 1);
    cells +=
      '<button type="button" class="cell ' +
      classes[k] +
      (i === selected ? " selected" : "") +
      '" aria-pressed="' +
      (selected === i) +
      '" tabindex="' +
      (i === (selected < 0 ? errAt : selected) ? 0 : -1) +
      '" title="' +
      txt +
      '" aria-label="' +
      txt +
      '" data-index="' +
      i +
      '" onclick="selectCell(' +
      i +
      ')">' +
      (k === 3 ? "×" : "") +
      "</button>";
    if (i % 32 === 0) axis += "<span>" + i / 8 + " " + gi() + "</span>";
  }
  return (
    '<div class="panel map"><div class="between mapTop"><h2 class="row">' +
    ic("LayoutGrid") +
    t("Карта физической памяти", "Physical memory map") +
    "</h2><small>256 " +
    t("блоков", "blocks") +
    " × 128 " +
    mi() +
    '</small></div><div class="memory"><div class="axis">' +
    axis +
    '</div><div class="cells" role="group" aria-label="' +
    t("Участки памяти", "Memory regions") +
    '">' +
    cells +
    '</div></div><div class="legend">' +
    labels
      .map((n, i) => '<span><i class="' + classes[i] + '"></i>' + n + "</span>")
      .join("") +
    "</div>" +
    (selected >= 0
      ? '<div class="between mapReadout"><b>' +
        labels[state(selected)] +
        " · " +
        t("Блок", "Block") +
        " " +
        (selected + 1) +
        '</b><span class="mono">' +
        hex(selected * 2 ** 27) +
        " – " +
        hex((selected + 1) * 2 ** 27 - 1) +
        '</span><button onclick="selectCell(-1)">' +
        t("Скрыть", "Close") +
        "</button></div>"
      : "") +
    "</div>"
  );
}
function selectCell(i) {
  selected = i;
  $(".map").outerHTML = map();
  if (i >= 0) $('[data-index="' + i + '"]').focus({ preventScroll: true });
}
function log() {
  return (
    '<div class="panel log"><div class="between"><h2 class="row">' +
    ic("AlertTriangle") +
    t("Журнал ошибок", "Mismatch log") +
    '</h2><button onclick="go(2)">' +
    t("Подробнее", "Details") +
    ic("ChevronRight") +
    '</button></div><div class="loggrid">' +
    [
      [t("Время", "Time"), errTime],
      [t("Физический адрес", "Physical address"), addr],
      [t("Записано", "Written"), expected],
      [
        t("Прочитано", "Read"),
        actual.slice(0, 9) + '<span class="bad">2</span>' + actual.slice(10),
      ],
      [t("Бит", "Bit"), "25 · 0→1"],
    ]
      .map(([k, v]) => "<div><small>" + k + "</small><b>" + v + "</b></div>")
      .join("") +
    "</div></div>"
  );
}
function diagnostics() {
  const pct = Math.round((done / 248) * 100);
  return (
    heading(
      t("Диагностика памяти", "Memory diagnostics"),
      subtitle() +
        " &nbsp; / &nbsp; " +
        t("Проход ", "Pass ") +
        (preset === 2 ? Math.min(2, passes) : 1) +
        t(" из ", " of ") +
        passes,
    ) +
    '<div class="content"><div class="panel"><div class="between"><div class="algorithm row">' +
    ic("Activity") +
    alg() +
    "<small>" +
    t("Алгоритм ", "Check ") +
    Math.min(counts[preset], 6) +
    t(" из ", " of ") +
    counts[preset] +
    '</small></div><div class="badge ' +
    (paused ? "hold" : "") +
    '"><i></i>' +
    (paused ? t("На паузе", "Paused") : t("Идёт проверка", "Testing")) +
    "</div></div>" +
    '<div class="progress"><div class="track"><div style="width:' +
    pct +
    '%"></div></div><strong>' +
    pct +
    "%</strong></div>" +
    stats([
      [
        "MemoryStick",
        t("Текущий этап", "Current step"),
        fmt(done / 8) + " <span>/ 31 " + gi() + "</span>",
      ],
      ["Clock3", t("Прошло", "Elapsed"), clock(elapsed), "mono"],
      [
        "Timer",
        t("До конца этапа", "Step remaining"),
        "≈ " + clock(Math.round((elapsed * (248 - done)) / done)),
        "mono",
      ],
      ["CircleAlert", t("Ошибки", "Errors"), "1", "bad"],
    ]) +
    "</div>" +
    map() +
    log() +
    "</div>" +
    footer(
      key(
        "Space",
        paused ? t("Продолжить", "Resume") : t("Пауза", "Pause"),
        "pause()",
      ) + key("Esc", t("К выбору теста", "Test setup"), "go(0)"),
      button(
        paused ? t("Продолжить", "Resume") : t("Пауза", "Pause"),
        paused ? "Play" : "Pause",
        "pause()",
        "secondary",
      ) + button(t("Показать итог", "View result"), "FileText", "go(2)"),
    )
  );
}
function report() {
  const stop = failfast;
  const steps = counts[preset] * passes,
    passed = stop ? Math.min(5, counts[preset] - 1) : steps;
  const data = [
    [t("Алгоритм", "Algorithm"), alg()],
    [t("Физический адрес", "Physical address"), addr],
    [t("Записано", "Written"), "0x" + expected],
    [t("Прочитано", "Read"), "0x" + actual],
    ["XOR", "0x" + actual],
  ];
  const advice = [
    [
      t("Сохраните отчёт", "Save this report"),
      t(
        "Запишите адрес и значения для сравнения со следующим запуском.",
        "Keep the address and values for your next test.",
      ),
    ],
    [
      t("Повторите без разгона", "Retest at default settings"),
      t(
        "Отключите XMP или EXPO и повторите тот же набор проверок.",
        "Turn off XMP or EXPO and repeat the same checks.",
      ),
    ],
    [
      t("Проверьте модули отдельно", "Test modules individually"),
      t(
        "Если ошибка повторяется, проверьте каждую планку в рекомендованном слоте.",
        "If the issue recurs, test each module in the recommended slot.",
      ),
    ],
  ];
  return (
    heading(
      t("Результат проверки", "Test result"),
      subtitle() +
        " &nbsp; / &nbsp; " +
        (stop ? t("Остановлена", "Stopped") : t("Завершена", "Complete")),
    ) +
    '<div class="content"><div class="panel result"><div class="resultLead"><div class="resultIcon">' +
    ic("AlertTriangle") +
    "</div><div><h2>" +
    t("Обнаружена 1 ошибка", "1 mismatch detected") +
    "</h2><p>" +
    t(
      "Прочитанное значение отличается от записанного на один бит.",
      "The read value differs from the written value by one bit.",
    ) +
    "</p></div></div>" +
    stats([
      ["MemoryStick", t("Объём теста", "Test size"), "31 " + gi()],
      [
        "CheckCheck",
        t("Этапы", "Steps"),
        passed + " <span>/ " + steps + "</span>",
      ],
      [
        "Clock3",
        t("Длительность", "Duration"),
        stop ? errTime : "00:21:27",
        "mono",
      ],
      ["CircleAlert", t("Ошибки", "Errors"), "1", "bad"],
    ]) +
    '</div><div class="analysis"><div class="panel"><h2 class="heading row">' +
    ic("Binary") +
    t("Разбор ошибки", "Mismatch details") +
    "</h2>" +
    data
      .map(
        ([a, b], i) =>
          '<div class="field"><span>' +
          a +
          '</span><b class="' +
          (i === 3 ? "bad" : "") +
          '">' +
          b +
          "</b></div>",
      )
      .join("") +
    '<div class="bitbox"><div class="between"><small>' +
    t("Изменение бита", "Bit change") +
    '</small><b class="bad">' +
    t("Бит 25", "Bit 25") +
    ' &nbsp; 0 → 1</b></div><div class="bits">' +
    Array.from(
      { length: 64 },
      (_, i) =>
        '<i class="' +
        (i === 38 ? "flip" : "") +
        '" title="' +
        (63 - i) +
        '"></i>',
    ).join("") +
    "</div><small>" +
    t(
      "Верхний ряд — биты 63–32, нижний — 31–0.",
      "Top row · bits 63–32. Bottom row · bits 31–0.",
    ) +
    "</small></div></div>" +
    '<div class="panel"><h2 class="row heading">' +
    ic("ShieldCheck") +
    t("Что делать дальше", "Next steps") +
    "</h2>" +
    advice
      .map(
        ([a, b], i) =>
          '<div class="next"><em>0' +
          (i + 1) +
          "</em><div><b>" +
          a +
          "</b>" +
          b +
          "</div></div>",
      )
      .join("") +
    '</div></div><div class="info">' +
    ic("Info") +
    t(
      "Физический адрес сам по себе не позволяет определить неисправную планку памяти.",
      "A physical address alone cannot identify a faulty memory module.",
    ) +
    "</div></div>" +
    footer(
      key("Esc", t("К выбору теста", "Test setup"), "go(0)"),
      button(
        t("Сохранить TXT", "Save TXT"),
        "ArrowDownToLine",
        "save()",
        "secondary",
      ) + button(t("Повторить тест", "Run again"), "RotateCcw", "start()"),
    )
  );
}
function save() {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob(
      [
        "\ufeffRAMzes Boot · " +
          t(
            "Демонстрационные данные. Реальная проверка не проводилась.",
            "Sample data. No actual test was run.",
          ) +
          "\n\n" +
          $(".content").innerText,
      ],
      { type: "text/plain;charset=utf-8" },
    ),
  );
  a.download = "RAMzes-Boot-DEMO.txt";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
function render() {
  nav();
  $("main").innerHTML = [setup, diagnostics, report][page]();
}
function choose(i) {
  preset = (i + 3) % 3;
  passes = preset === 2 ? 3 : 1;
  remaining = 10;
  render();
}
function switchLanguage() {
  en = !en;
  render();
}
function go(i) {
  page = i;
  selected = -1;
  remaining = 10;
  paused = false;
  running = i === 1;
  elapsed = 872;
  done = 168;
  render();
  window.scrollTo(0, 0);
}
function start() {
  go(failfast ? 2 : 1);
  running = !failfast;
}
function pause() {
  paused = !paused;
  running = !paused;
  render();
}
document.addEventListener("keydown", (e) => {
  if (e.target.tagName === "SELECT" || e.metaKey || e.altKey || e.ctrlKey)
    return;
  const k = e.key;
  if (["1", "2", "3"].includes(k)) {
    e.preventDefault();
    go(Number(k) - 1);
    return;
  }
  if (k === "Escape") {
    e.preventDefault();
    if (selected >= 0) selectCell(-1);
    else go(0);
    return;
  }
  if (page === 1 && k.startsWith("Arrow")) {
    const index =
      e.target.dataset.index != null
        ? Number(e.target.dataset.index)
        : selected < 0
          ? errAt
          : selected;
    const delta = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -32, ArrowDown: 32 }[
      k
    ];
    if (delta) {
      e.preventDefault();
      selectCell(Math.min(255, Math.max(0, index + delta)));
    }
    return;
  }
  if (page === 0 && ["ArrowLeft", "ArrowRight"].includes(k)) {
    e.preventDefault();
    choose(preset + (k === "ArrowLeft" ? -1 : 1));
    return;
  }
  if (page === 0 && k === "Enter" && e.target.tagName !== "BUTTON") {
    e.preventDefault();
    start();
  }
  if (page === 1 && k === " " && e.target.tagName !== "BUTTON") {
    e.preventDefault();
    pause();
  }
});
setInterval(() => {
  if (page === 0 && auto) {
    remaining--;
    if (remaining === 0) {
      auto = false;
      start();
    } else {
      const b = $(".footer .primary");
      b.lastChild.nodeValue =
        t("Запустить проверку", "Start test") +
        " · " +
        remaining +
        " " +
        t("с", "s");
    }
  }
  if (page === 1 && running && !paused && selected < 0) {
    done++;
    elapsed = Math.round((done * 1287) / 248);
    if (done >= 248) {
      go(2);
      return;
    }
    const pct = Math.round((done / 248) * 100);
    $(".track div").style.width = pct + "%";
    $(".progress strong").textContent = pct + "%";
    const values = document.querySelectorAll(".stat strong");
    values[0].firstChild.nodeValue = fmt(done / 8) + " ";
    values[1].textContent = clock(elapsed);
    values[2].textContent = "≈ " + clock(1287 - elapsed);
    for (const i of [done + 7, done + 11]) {
      if (i >= 256) continue;
      const cell = $('[data-index="' + i + '"]');
      cell.className = "cell " + classes[state(i)];
      cell.title =
        legend()[state(i)] +
        " · " +
        hex(i * 2 ** 27) +
        " – " +
        hex((i + 1) * 2 ** 27 - 1);
      cell.setAttribute("aria-label", cell.title);
    }
  }
}, 1000);
render();
