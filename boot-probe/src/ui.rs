use crate::{Firmware, MIB, Mode, graphics::*};
use ramzes_core::Algorithm;
use uefi::Status;

#[derive(Clone, Copy)]
pub struct Language(pub bool);
impl Language {
    fn t<'a>(self, ru: &'a str, en: &'a str) -> &'a str {
        if self.0 { en } else { ru }
    }
    fn name(self, mode: Mode) -> &'static str {
        match mode {
            Mode::Quick => self.t("Быстрая", "Quick"),
            Mode::Standard => self.t("Тщательная", "Thorough"),
            Mode::Extended => self.t("Длительная", "Extended"),
        }
    }
}

impl Screen {
    fn layout(&mut self, l: Language, stage: usize) -> (usize, usize) {
        let side = (self.w / 5).clamp(204, 258);
        let margin = if self.w < 960 { 20 } else { 32 };
        let (x, w) = (side + margin, self.w - side - margin * 2);
        self.rect(0, 0, self.w, self.h, BG);
        self.rect(0, 0, side, self.h, SIDE);
        self.rect(side, 0, 1, self.h, LINE);
        self.logo(9, 20);
        let end = self.label(78, 29, TITLE, MINT, "RAM");
        self.label(end, 29, TITLE, INK, "zes");
        self.label(80, 61, TEXT, MUTED, "BOOT   /   x64");
        let titles = [
            l.t("Выбор теста", "Test setup"),
            l.t("Диагностика", "Diagnostics"),
            l.t("Результат", "Result"),
        ];
        for (i, name) in titles.iter().enumerate() {
            let y = 113 + i * 55;
            let col = if i == stage {
                self.card(12, y, side - 24, 46, TINT);
                MINT
            } else {
                MUTED
            };
            self.label(25, y + 13, TEXT, col, format_args!("0{}", i + 1));
            self.label(57, y + 11, BOLD, col, name);
        }
        self.rect(20, 300, side - 40, 1, LINE);
        self.label(24, 326, TEXT, MUTED, l.t("Тестовый буфер", "Test buffer"));
        self.label(
            24,
            353,
            TITLE,
            INK,
            format_args!("{} {}", MIB, l.t("МиБ", "MiB")),
        );
        self.label(24, 405, TEXT, MUTED, l.t("Среда", "Environment"));
        self.label(24, 429, BOLD, INK, "UEFI  /  GOP");
        self.label(24, self.h - 88, TEXT, MUTED, "KOS LAB");
        self.label(
            24,
            self.h - 59,
            TEXT,
            INK,
            concat!("RAMzes v", env!("CARGO_PKG_VERSION")),
        );
        self.label(
            x,
            25,
            TEXT,
            MUTED,
            l.t(
                "RAMzes Boot    /    Экспериментальная версия",
                "RAMzes Boot    /    Experimental build",
            ),
        );
        self.label(
            x,
            54,
            TITLE,
            INK,
            [
                l.t("Выбор проверки", "Choose a test"),
                l.t("Диагностика памяти", "Memory diagnostics"),
                l.t("Результат проверки", "Test result"),
            ][stage],
        );
        self.rect(x, self.h - 76, w, 1, LINE);
        (x, w)
    }

    pub fn menu(&mut self, l: Language, mode: Mode) -> bool {
        let (x, w) = self.layout(l, 0);
        let pitch = (self.h - 300) / 3;
        for (i, m) in Mode::ALL.iter().enumerate() {
            let y = 112 + i * pitch;
            let selected = *m == mode;
            let c = if selected { MINT } else { LINE };
            self.card(x, y, w, pitch - 12, c);
            self.card(
                x + 1,
                y + 1,
                w - 2,
                pitch - 14,
                if selected { TINT } else { PANEL },
            );
            self.label(
                x + 21,
                y + pitch / 2 - 20,
                BOLD,
                [0x8fa6ff, MINT, 0xbd94ff][i],
                format_args!("0{}", i + 1),
            );
            self.label(
                x + 68,
                y + pitch / 2 - 35,
                BOLD,
                if selected { MINT } else { INK },
                l.name(*m),
            );
            self.label(
                x + 68,
                y + pitch / 2 - 4,
                TEXT,
                MUTED,
                [
                    l.t("2 алгоритма   /   1 проход", "2 algorithms   /   1 pass"),
                    l.t("6 алгоритмов   /   1 проход", "6 algorithms   /   1 pass"),
                    l.t(
                        "10 алгоритмов   /   3 прохода",
                        "10 algorithms   /   3 passes",
                    ),
                ][i],
            );
            if selected {
                self.label(x + w - 92, y + pitch / 2 - 16, TEXT, MINT, "ENTER");
            }
        }
        self.label(
            x,
            self.h - 167,
            BOLD,
            GOLD,
            l.t(
                "Проверяется только буфер 4 МиБ",
                "Only the 4 MiB test buffer is checked",
            ),
        );
        self.label(
            x,
            self.h - 132,
            TEXT,
            MUTED,
            l.t(
                "Это пробный запуск. Полная проверка ОЗУ недоступна.",
                "This probe cannot test all installed RAM.",
            ),
        );
        self.label(
            x,
            self.h - 49,
            TEXT,
            INK,
            l.t(
                "1-3  Выбор    Enter  Старт    L  English    T  Текст    Esc  Выход",
                "1-3  Select    Enter  Start    L  Русский    T  Text    Esc  Exit",
            ),
        );
        self.present()
    }

    pub fn run_view(
        &mut self,
        l: Language,
        mode: Mode,
        f: &Firmware,
        result: Option<Status>,
    ) -> bool {
        let (x, w) = self.layout(l, if result.is_some() { 2 } else { 1 });
        let total = mode.steps();
        let pct = f.done * 100 / total;
        let (heading, accent) = match result {
            None => (Algorithm::ALL[f.done % mode.count()].name(), BLUE),
            Some(_) if f.first.is_some() => (l.t("Обнаружена ошибка", "Mismatch detected"), RED),
            Some(Status::SUCCESS) => (l.t("В буфере ошибок нет", "No buffer mismatches"), MINT),
            Some(Status::ABORTED) => (l.t("Проверка остановлена", "Test cancelled"), GOLD),
            Some(_) => (l.t("Сбой проверки", "Probe failed"), RED),
        };
        let y = 108;
        self.card(x, y, w, 161, PANEL);
        self.label(x + 20, y + 18, BOLD, accent, heading);
        self.label(x + w - 91, y + 15, TITLE, accent, format_args!("{pct}%"));
        self.rect(x + 20, y + 64, w - 40, 8, LINE);
        self.rect(
            x + 20,
            y + 64,
            (w - 40) * f.done / total,
            8,
            if result.is_none() { MINT } else { accent },
        );
        for (i, key) in [
            l.t("Режим", "Mode"),
            l.t("Этапы", "Steps"),
            l.t("Сверки", "Checks"),
        ]
        .iter()
        .enumerate()
        {
            self.label(x + 20 + i * w / 3, y + 91, TEXT, MUTED, key);
        }
        self.label(x + 20, y + 115, BOLD, INK, l.name(mode));
        self.label(
            x + 20 + w / 3,
            y + 115,
            BOLD,
            INK,
            format_args!("{} / {}", f.done, total),
        );
        self.label(
            x + 20 + 2 * w / 3,
            y + 115,
            BOLD,
            INK,
            format_args!("{} / {}", f.checks, mode.checks()),
        );
        let y = 287;
        self.card(x, y, w, self.h - y - 96, PANEL);
        let left = x + 20;
        if let Some(fault) = f.first {
            let xor = fault.expected ^ fault.actual;
            self.label(left, y + 13, BOLD, RED, fault.algorithm.name());
            self.label(
                left,
                y + 45,
                TEXT,
                INK,
                format_args!(
                    "{} +{} B     /     {} {}",
                    l.t("В буфере", "Buffer offset"),
                    fault.offset,
                    l.t("Проход", "Pass"),
                    fault.pass
                ),
            );
            for (i, (label, value)) in [
                (l.t("Записано", "Expected"), fault.expected),
                (l.t("Прочитано", "Read"), fault.actual),
                ("XOR", xor),
            ]
            .iter()
            .enumerate()
            {
                self.label(left, y + 73 + i * 25, TEXT, MUTED, label);
                self.label(
                    left + 142,
                    y + 73 + i * 25,
                    TEXT,
                    if i == 0 { INK } else { RED },
                    format_args!("0x{value:016X}"),
                );
            }
            if xor.is_power_of_two() {
                let bit = xor.trailing_zeros();
                let before = (fault.expected >> bit) & 1;
                self.label(
                    left,
                    y + 151,
                    TEXT,
                    INK,
                    format_args!(
                        "{} {bit}    {before} -> {}    /    63..32, 31..0",
                        l.t("Бит", "Bit"),
                        before ^ 1
                    ),
                );
            } else {
                self.label(
                    left,
                    y + 151,
                    TEXT,
                    INK,
                    format_args!(
                        "{} {}   /   63..32, 31..0",
                        l.t("Изменено битов", "Changed bits"),
                        xor.count_ones()
                    ),
                );
            }
            if self.h >= 710 {
                self.rect(left, y + 232, w - 40, 1, LINE);
                self.label(
                    left,
                    y + 253,
                    TEXT,
                    INK,
                    l.t(
                        "Остановка при первом расхождении. Сфотографируйте результат.",
                        "Stopped on first mismatch. Photograph the result.",
                    ),
                );
                self.label(
                    left,
                    y + 285,
                    TEXT,
                    MUTED,
                    l.t(
                        "Смещение в буфере не указывает на конкретный модуль.",
                        "The buffer offset cannot identify a DIMM.",
                    ),
                );
            }
            let unit = (w - 40) / 32;
            for i in 0..64 {
                self.rect(
                    left + i % 32 * unit,
                    y + 178 + i / 32 * 15,
                    unit - 3,
                    12,
                    if xor & (1u64 << (63 - i)) != 0 {
                        RED
                    } else {
                        LINE
                    },
                );
            }
        } else {
            self.label(
                left,
                y + 20,
                BOLD,
                INK,
                l.t("Этапы проверки", "Test sequence"),
            );
            let unit = (w - 40) / mode.count();
            for i in 0..total {
                let col = if i < f.done {
                    MINT
                } else if i == f.done {
                    accent
                } else {
                    LINE
                };
                self.rect(
                    left + i % mode.count() * unit,
                    y + 64 + i / mode.count() * 21,
                    unit - 5,
                    16,
                    col,
                );
            }
            let rows = mode.count().div_ceil(2);
            if self.h >= 610 + rows * 29 {
                self.rect(left, y + 211, w - 40, 1, LINE);
                let pass_start = f.done.min(total - 1) / mode.count() * mode.count();
                for (i, algo) in Algorithm::ALL[..mode.count()].iter().enumerate() {
                    let index = pass_start + i;
                    let color = if index < f.done {
                        MINT
                    } else if index == f.done {
                        accent
                    } else {
                        MUTED
                    };
                    let col = left + (i / rows) * (w - 40) / 2;
                    let top = y + 229 + (i % rows) * 29;
                    self.label(col, top, TEXT, color, format_args!("{:02}", i + 1));
                    self.label(
                        col + 36,
                        top,
                        TEXT,
                        if index == f.done { accent } else { INK },
                        algo.name(),
                    );
                }
            }
            let note = match result {
                None => l.t(
                    "Каждая ячейка обозначает один алгоритм за проход.",
                    "Each cell is one algorithm in one pass.",
                ),
                Some(Status::SUCCESS) => l.t(
                    "Результат относится только к выделенным 4 МиБ.",
                    "The result covers only the allocated 4 MiB.",
                ),
                Some(Status::ABORTED) => l.t(
                    "Оставшиеся этапы не проверены.",
                    "Remaining steps were not completed.",
                ),
                Some(_) => l.t(
                    "Не удалось завершить проверку.",
                    "The probe could not finish.",
                ),
            };
            self.label(left, y + 141, TEXT, INK, note);
            if let Some(status) = result {
                self.label(
                    left,
                    y + 174,
                    TEXT,
                    MUTED,
                    format_args!("UEFI   /   {status:?}"),
                );
            } else {
                self.label(
                    left,
                    y + 174,
                    TEXT,
                    MUTED,
                    format_args!(
                        "{} {} / {}",
                        l.t("Проход", "Pass"),
                        f.done / mode.count() + 1,
                        mode.passes()
                    ),
                );
            }
        }
        self.label(
            x,
            self.h - 49,
            TEXT,
            INK,
            if result.is_some() {
                l.t(
                    "Enter  Выбор теста      L  English      Esc  Выход",
                    "Enter  Test setup      L  Русский      Esc  Exit",
                )
            } else {
                l.t("Esc  Остановить проверку", "Esc  Stop the test")
            },
        );
        self.present()
    }
}
