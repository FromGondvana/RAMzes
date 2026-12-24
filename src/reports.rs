use crate::{INVALID, PRESSURE, Report};
use serde::{Deserialize, Serialize};
use std::{
    fmt::Write as _,
    fs,
    io::{self, Write},
    path::PathBuf,
};
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "UPPERCASE")]
pub struct Summary {
    pub ru: String,
    pub en: String,
}
fn summary(ru: &str, en: &str) -> Summary {
    Summary {
        ru: ru.into(),
        en: en.into(),
    }
}
pub fn explain(r: &Report) -> Summary {
    let bench = r.config.mode == "benchmark";
    if r.errors > 0 || r.status == "errors" {
        let mut s = summary(
            "При чтении данные отличались от записанных. Сохраните отчёт и повторите проверку. Если ошибка повторится, проверьте память с загрузочного носителя. По этому отчёту нельзя определить неисправную планку.",
            "The values read back did not match the data written. Save the report and repeat the test. If it happens again, run a bootable memory test. This report cannot identify a faulty module.",
        );
        if matches!(r.status.as_str(), "cancelled" | "failed") {
            s.ru.insert_str(0, "Проверка прервалась, но уже выявила ошибки. ");
            s.en.insert_str(0, "The test stopped after detecting errors. ");
        }
        if r.status == "errors" && r.config.stop_on_error {
            s.ru.insert_str(0, "Проверка остановлена при первой ошибке. ");
            s.en.insert_str(0, "Testing stopped at the first mismatch. ");
        }
        if r.status == "partial" {
            s.ru.insert_str(
                0,
                "Промежуточный отчёт. Проверка могла продолжаться после записи. ",
            );
            s.en.insert_str(
                0,
                "Partial report. The test may have continued after this snapshot. ",
            );
        }
        if let Some(first) = r.faults.first() {
            let count = r
                .faults
                .iter()
                .map(|f| f.offset)
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            let _ = write!(
                s.ru,
                " Разных смещений в отчёте — {count}. Первая ошибка в {}. Повторите эту проверку на штатных настройках памяти.",
                first.algorithm
            );
            let _ = write!(
                s.en,
                " Distinct offsets in this report — {count}. First mismatch in {}. Repeat that test with default memory settings.",
                first.algorithm
            );
        }
        return s;
    }
    match r.status.as_str() {
        "cancelled" if bench => summary(
            "Измерения остановлены. Для сравнения скорости повторите весь набор при той же нагрузке.",
            "Measurements stopped. Repeat the full set under the same load to compare performance.",
        ),
        "cancelled" if r.config.continuous => summary(
            "До остановки ошибок не обнаружено. Счётчик этапов относится к последнему проходу. Для проверки с фиксированным числом проходов отключите режим «До остановки».",
            "No mismatches were found before the run stopped. The step count covers the last pass. Turn off Continuous for a fixed number of passes.",
        ),
        "cancelled" => summary(
            "Проверка остановлена. Нулевой счётчик ошибок относится только к выполненной части. Запустите проверку заново и дождитесь завершения.",
            "Testing stopped. Zero errors only covers the portion tested. Run the test again and let it finish.",
        ),
        "failed" if r.message.starts_with(PRESSURE) => summary(
            "Для Windows и других программ осталось бы слишком мало свободной памяти. Закройте лишние программы или уменьшите объём теста и повторите запуск.",
            "The run could not keep enough memory free for Windows and other apps. Close other apps or reduce the test size and try again.",
        ),
        "failed"
            if r.message.starts_with("VirtualAlloc")
                || r.message.starts_with("NtAllocateVirtualMemory") =>
        {
            summary(
                "Windows не удалось выделить память. Уменьшите объём теста и повторите запуск.",
                "Windows could not allocate memory. Reduce the test size and try again.",
            )
        }
        "failed"
            if r.message.starts_with("another RAMzes") || r.message.starts_with("another KOS") =>
        {
            summary(
                "В другом окне или терминале уже идёт проверка или измерение. Дождитесь окончания и повторите запуск.",
                "Another test or benchmark is running. Wait for it to finish and try again.",
            )
        }
        "failed" if r.message.starts_with(INVALID) => summary(
            "Не удалось начать работу с выбранными параметрами. Проверьте объём памяти, число потоков и параметры режима.",
            "The selected settings are invalid. Check memory size, thread count and mode settings.",
        ),
        "failed" => summary(
            "Запуск завершился с технической ошибкой. Повторите запуск. Если проблема сохранится, передайте специалисту отчёт с техническими сведениями.",
            "The run failed. Try again. If the problem persists, share the report and its technical details with support.",
        ),
        "completed" if bench => summary(
            "Скорость показывает, сколько данных передаётся за секунду, а задержка — сколько времени занимает одно обращение к памяти. Для поиска ошибок запустите «Проверку памяти».",
            "Memory bandwidth shows how much data moves per second. Latency is the time for one memory access. Use Memory Test to check for errors.",
        ),
        "completed" => summary(
            "Все прочитанные данные совпали с записанными. Проверка охватила только ту часть памяти, которую выделила Windows. Если сбои повторяются, проверьте память с загрузочного носителя.",
            "No mismatches were found in the memory allocated by Windows. This covers only part of your RAM. If problems persist, run a bootable memory test.",
        ),
        _ => r.description.clone(),
    }
}
fn dir() -> io::Result<PathBuf> {
    #[cfg(windows)]
    let root = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    let d = root
        .filter(|v| v.is_absolute())
        .ok_or_else(|| io::Error::other("missing user config directory"))?
        .join("KOS MemTest/history");
    fs::create_dir_all(&d)?;
    Ok(d)
}
fn filename(r: &Report, partial: bool) -> io::Result<String> {
    let id = r
        .started
        .timestamp_nanos_opt()
        .ok_or_else(|| io::Error::other("invalid timestamp"))?;
    let suffix = if partial { "partial.json" } else { "json" };
    Ok(format!("{id:019}.{suffix}"))
}

// Only write a checkpoint when new faults appeared since the last update.
// Never write in worker loops or during benchmark timings.
fn store(d: &std::path::Path, r: &Report, partial: bool) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(d)?;
    tmp.write_all(&serde_json::to_vec(r)?)?;
    tmp.as_file().sync_all()?;
    let path = d.join(filename(r, partial)?);
    if partial {
        tmp.persist(path)?;
    } else {
        tmp.persist_noclobber(path)?;
        if r.errors > 0 {
            match fs::remove_file(d.join(filename(r, true)?)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => eprintln!("Checkpoint: {e}"),
                _ => (),
            }
        }
    }
    Ok(())
}
pub fn save(r: &Report) -> io::Result<()> {
    store(&dir()?, r, false)
}
fn checkpoint(d: &std::path::Path, control: &crate::Control, r: &Report) -> io::Result<usize> {
    let mut partial = r.clone();
    partial.faults = control.faults.lock().unwrap().clone();
    partial.errors = partial.faults.len();
    partial.status = "partial".into();
    partial.description = explain(&partial);
    store(d, &partial, true)?;
    Ok(partial.errors)
}
pub fn run_with_checkpoints(
    config: crate::Config,
    control: &crate::Control,
    mut update: impl FnMut(&Report),
) -> Report {
    let mut saved = 0;
    crate::run(config, control, |r| {
        if r.errors > saved {
            match dir().and_then(|d| checkpoint(&d, control, r)) {
                Ok(n) => saved = n,
                Err(e) => eprintln!("Checkpoint: {e}"),
            }
        }
        update(r)
    })
}
fn valid(id: &str) -> bool {
    id.strip_suffix(".partial.json")
        .or_else(|| id.strip_suffix(".json"))
        .is_some_and(|s| s.len() == 19 && s.bytes().all(|b| b.is_ascii_digit()))
}
pub fn list() -> io::Result<Vec<String>> {
    let mut ids = vec![];
    for entry in fs::read_dir(dir()?)? {
        let e = entry?;
        let name = e.file_name().to_string_lossy().to_string();
        if valid(&name) && e.file_type()?.is_file() {
            ids.push(name)
        }
    }
    ids.sort_unstable_by(|a, b| b.cmp(a));
    Ok(ids)
}
pub fn load(id: &str) -> io::Result<Report> {
    if !valid(id) {
        return Err(io::Error::other("invalid id"));
    }
    let path = dir()?.join(id);
    if !path.symlink_metadata()?.is_file() {
        return Err(io::Error::other("invalid report"));
    }
    let mut r: Report = serde_json::from_slice(&fs::read(path)?)?;
    for f in &mut r.faults {
        f.analyze()
    }
    r.description = explain(&r);
    Ok(r)
}
pub fn csv(r: &Report) -> io::Result<Vec<u8>> {
    let mut w = csv::Writer::from_writer(vec![]);
    w.write_record("start mode status seconds MiB errors operation threads GB/s ns cacheRisk pass offsetBytes expected actual detected application descriptionRU descriptionEN xor zeroToOne oneToZero reread1 reread2 reread3".split_whitespace())?;
    let mut row = |op: &str, n: usize, extra: Vec<String>, fault: Option<&crate::Fault>| {
        let mut v = vec![
            r.started.to_rfc3339(),
            r.config.mode.clone(),
            r.status.clone(),
            r.seconds.to_string(),
            r.config.mib.to_string(),
            r.errors.to_string(),
            op.to_owned(),
            n.to_string(),
        ];
        v.extend(extra);
        v.resize(16, String::new());
        v.extend([
            r.application.clone(),
            r.description.ru.clone(),
            r.description.en.clone(),
        ]);
        if let Some(f) = fault {
            if let Some(c) = &f.changes {
                v.extend([
                    c.xor.clone(),
                    format!("{:?}", c.zero_to_one),
                    format!("{:?}", c.one_to_zero),
                ]);
            }
            v.resize(22, String::new());
            if let Some(reads) = &f.rereads {
                v.extend(reads.iter().cloned())
            }
        }
        v.resize(25, String::new());
        for s in &mut v {
            if s.starts_with(['=', '+', '-', '@', '\t', '\r', '\n']) {
                s.insert(0, '\'')
            }
        }
        w.write_record(v)
    };
    row("", r.config.threads, vec![], None)?;
    for v in &r.results {
        row(
            &v.operation,
            v.threads,
            vec![
                v.gbs.to_string(),
                v.ns.to_string(),
                v.cache_risk.to_string(),
            ],
            None,
        )?
    }
    for f in &r.faults {
        row(
            &f.algorithm,
            r.config.threads,
            vec![
                String::new(),
                String::new(),
                String::new(),
                f.pass.to_string(),
                f.offset.to_string(),
                f.expected.clone(),
                f.actual.clone(),
                f.at.to_rfc3339(),
            ],
            Some(f),
        )?
    }
    w.into_inner().map_err(|e| e.into_error())
}
pub fn text(r: &Report, ru: bool) -> String {
    let t = |a: &'static str, b: &'static str| if ru { a } else { b };
    let mut s = format!(
        "{} · {} · {}\n{}\n{}\n\n",
        r.application,
        r.config.mode,
        r.started.to_rfc3339(),
        r.status,
        if ru {
            &r.description.ru
        } else {
            &r.description.en
        }
    );
    let _ = writeln!(
        s,
        "{} — {:.3} {}\n{} — {} {}\n{} — {}\n{} — {}/{}\n{} — {}",
        t("Время работы", "Duration"),
        r.seconds,
        t("с", "s"),
        t("Объём теста", "Test size"),
        r.config.mib,
        t("МиБ", "MiB"),
        t("Потоки", "Threads"),
        r.config.threads,
        t("Завершено этапов", "Steps completed"),
        r.done,
        r.steps,
        t("Проход", "Pass"),
        r.pass
    );
    if r.config.mode != "benchmark" {
        if r.config.stop_on_error {
            let _ = writeln!(
                s,
                "{}",
                t(
                    "Включена остановка при первой ошибке.",
                    "Stop on first error enabled."
                )
            );
        }
        if valid(&r.config.retest_of) {
            let _ = writeln!(
                s,
                "{} — {}",
                t("Исходный отчёт", "Original report"),
                r.config.retest_of
            );
        }
        let _ = writeln!(
            s,
            "{} — {}\n{} — {}",
            t("Ошибки данных", "Mismatches"),
            r.errors,
            t("Проверки", "Checks"),
            r.config.algorithms.join(", ")
        );
    }
    for v in &r.results {
        let (value, unit) = if v.ns > 0. {
            (v.ns, t("нс", "ns"))
        } else {
            (v.gbs, t("ГБ/с", "GB/s"))
        };
        let _ = writeln!(
            s,
            "{} · {} {} — {:.2} {}",
            v.operation,
            t("потоки", "threads"),
            v.threads,
            value,
            unit
        );
    }
    if r.results.iter().any(|v| v.cache_risk) {
        s.push_str(t(
            "Кеш процессора мог повлиять на измерения.\n",
            "CPU cache may have affected the measurements.\n",
        ))
    }
    for f in &r.faults {
        let _ = writeln!(
            s,
            "{} · {} · {} {} · {} {} B · {} → {}",
            f.at,
            f.algorithm,
            t("проход", "pass"),
            f.pass,
            t("смещение", "offset"),
            f.offset,
            f.expected,
            f.actual
        );
        if let Some(c) = &f.changes {
            let _ = writeln!(s, "{}", c.describe());
        }
        if let Some(values) = &f.rereads {
            let _ = writeln!(
                s,
                "{} — {}",
                t("Повторные чтения", "Immediate rereads"),
                values.join(", ")
            );
        }
    }
    if !r.message.is_empty() {
        let _ = writeln!(
            s,
            "{} — {}",
            t("Технические сведения", "Technical details"),
            r.message
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_replaced_by_final_report() {
        let d = tempfile::tempdir().unwrap();
        let c = crate::Control::default();
        let mut r = Report {
            started: chrono::Utc::now(),
            status: "running".into(),
            errors: 1,
            ..Default::default()
        };
        let mut f:crate::Fault=serde_json::from_str(r#"{"Algorithm":"Modulo Pattern","Pass":1,"Offset":8,"Expected":"0x0000000000000000","Actual":"0x8000000000000000","At":"2026-01-01T00:00:00Z"}"#).unwrap();
        f.analyze();
        c.record(f.clone());
        assert_eq!(checkpoint(d.path(), &c, &r).unwrap(), 1);
        c.record(f.clone());
        assert_eq!(checkpoint(d.path(), &c, &r).unwrap(), 2);
        let id = filename(&r, true).unwrap();
        assert!(valid(&id));
        let path = d.path().join(id);
        let snap: Report = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(snap.status, "partial");
        assert_eq!(snap.faults.len(), 2);
        r.status = "errors".into();
        r.faults = vec![f.clone(), f];
        r.errors = 2;
        store(d.path(), &r, false).unwrap();
        assert!(!path.exists());
        assert!(d.path().join(filename(&r, false).unwrap()).exists());
    }
    #[test]
    fn legacy_nullable_arrays() {
        let r: Report = serde_json::from_str(
            r#"{"Config":{"Algorithms":null,"MiB":16,"BlockKiB":64},"Faults":null,"Results":null}"#,
        )
        .unwrap();
        assert_eq!(r.config.mib, 16);
        assert!(r.faults.is_empty());
        assert!(!valid("../bad.json"));
        assert!(valid("1234567890123456789.json"));
    }
    #[test]
    fn interrupted_fault() {
        let mut r:Report=serde_json::from_str(r#"{"Status":"cancelled","Errors":1,"Faults":[{"Algorithm":"=test","Pass":1,"Offset":904,"Expected":"0xFFFFFFFFFFFFFFFF","Actual":"0xFFFFFFFEFFFFFFFF","At":"2026-01-01T00:00:00Z"}]}"#).unwrap();
        for f in &mut r.faults {
            f.analyze()
        }
        r.description = explain(&r);
        assert!(r.description.en.contains("after detecting errors"));
        assert!(text(&r, true).contains("0xFFFFFFFFFFFFFFFF"));
        let data = String::from_utf8(csv(&r).unwrap()).unwrap();
        assert!(data.contains("'=test"));
        assert!(data.contains("0x0000000100000000"));
        assert!(data.contains("904,0xFFFFFFFFFFFFFFFF,0xFFFFFFFEFFFFFFFF"));
    }
}
