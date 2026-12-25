<h1>
  <picture>
    <source type="image/svg+xml" srcset="frontend/public/branding/RAMzes-banner.svg">
    <img src="docs/RAMzes-banner.png" width="100%" alt="RAMzes">
  </picture>
</h1>

**English** · [Русский](README.ru.md)

**RAMzes v0.3.0** tests RAM and measures memory performance on Windows 10 and 11 (x64). The desktop app and CLI run offline without installation, extra drivers, or administrator privileges.

[Build for Windows](#build-from-source) · [Quick start](#quick-start) · [Read a report](#read-the-report) · [CLI](docs/cli.en.md) · [Boot Probe](#ramzes-boot-probe) · [Releases][releases]

![RAMzes Memory Test showing Quick, Thorough, and Extended tests with estimated memory sizes](docs/screenshots/ramzes-home.en.png)

## What's new in 0.3.0

- **Shared Rust core.** Desktop, CLI and Boot Probe use the same ten algorithms from [ramzes-core](crates/ramzes-core/src/lib.rs). Windows retains the history of earlier Go runs.
- **Mismatch analysis.** The first mismatch appears on a 64-bit grid with the changed positions and directions. Stopping a run preserves the mismatches already found.
- **Repeatable tests.** Save a custom preset, rerun just the checks that found errors and compare the results with the original report.

## Quick start

1. After building, open the `dist` folder and run `RAMzes.exe`.
2. To switch from Russian to English, open **Настройки** (Settings) in the sidebar and select **English** under **Язык** (Language).
3. Save your work. Open **Memory Test** and select **Quick**. The test starts immediately.
4. When the test finishes, select **Report**. You can reopen saved runs in **History**.

<details>
<summary>If the app window doesn't open</summary>

The desktop app requires [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/#download). If it's missing, choose **Evergreen Standalone Installer → x64**. You can also run `ramzes-cli.exe` from PowerShell without WebView2. Windows SmartScreen may display a warning because the binaries are unsigned.

</details>

## Choose a memory test

| When to run it | Test | Memory used |
| --- | --- | --- |
| For a first check | **Quick** · 2 checks | Up to 512 MiB |
| After installing new RAM | **Thorough** · 6 checks | Up to half of available RAM |
| If the PC freezes or restarts intermittently | **Extended** · 10 checks per pass, 3 passes | Up to half of available RAM |

RAMzes writes known values to memory and checks what it reads back. **Extended** includes [Bit Fade](docs/algorithms.en.md), which checks whether data survives a one-minute wait. Each pass includes two waits, for a total of six minutes across three passes. You can stop the test [during a wait](docs/screenshots/ramzes-run.en.png).

The sizes shown above the Start buttons are estimates. RAMzes checks available memory again at launch and leaves a reserve for Windows. You can increase the reserve in **Settings**.

<details>
<summary>Set the test size, thread count, and individual checks</summary>

Open **Memory Test → Advanced** to set the memory size and thread count. Choose **Custom** to select checks and set the number of passes. Enable **Continuous** to repeat the checks until you stop the test.

Select **Start** inside **Advanced** to apply your settings. The three preset buttons always choose their own settings. In Advanced and on the command line, automatic sizing is capped at 512 MiB.

</details>

## Read the report

In this example, RAMzes tested **32 MiB** and completed **2 of 2 steps** with no errors. The step count tells you how many checks finished. The test size tells you how much memory RAMzes used.

![Quick test report showing 32 MiB tested, two steps completed, and zero mismatches](docs/screenshots/ramzes-report.en.png)

- **No errors found.** All values matched. If the computer still freezes or restarts, run a bootable memory test.
- **One or more mismatches.** Save the report and repeat the test with the same settings. If the error recurs, confirm it with an independent bootable memory test.
- **Stopped or failed.** Check how far the test got and whether it found any errors before stopping. If the run failed, open **Technical details** and follow the recommendation in the report.

> **Coverage limits.** Windows makes only part of your RAM available for testing. Even a clean Extended run cannot rule out a faulty module. The offset of a mismatch cannot identify a physical memory stick. [How Windows affects testing](docs/limitations.en.md)

### Save a report

In **History**, select a run by date and time. Choose **CSV** for a spreadsheet or **JSON** for the full configuration and results. RAMzes also exports a [plain-text summary](docs/report-example.en.txt) in the interface language.

The desktop app and CLI share a local history folder at `%APPDATA%\KOS MemTest\history`.

## Compare memory performance

Open **Benchmark** and select at least two threads. RAMzes runs each operation first with one thread and then with the selected thread count, using the same buffer size.

| Metric | How to compare results |
| --- | --- |
| Read, write, and copy bandwidth (GB/s) | Higher values mean more data transferred per second. |
| Access latency (ns) | Lower values mean less time per dependent memory access. |

To compare two configurations, save the first run as CSV. Repeat the benchmark with the same buffer size, block size, and thread count under a similar background load. If RAMzes flags a possible CPU cache effect, try a larger buffer within the safe limit and repeat both runs.

## Command line

Open PowerShell in the folder containing `ramzes-cli.exe`.

```powershell
# Show memory and module information
.\ramzes-cli.exe -mode info

# Run a quick test and print the summary in English
$report = .\ramzes-cli.exe -mode quick | ConvertFrom-Json
$report.Description.EN

# Measure each operation five times and save the results to a new file
.\ramzes-cli.exe -mode benchmark -threads 2 -mib 512 -rounds 5 -csv bench.csv
```

[CLI options, examples, and exit codes](docs/cli.en.md)

## Investigate a mismatch

In **History**, select a report and choose a reference run under **Compare with**. Use the same settings and load for both runs. The report shows [changed bits and a map of offsets](docs/algorithms.en.md#understanding-a-mismatch). Additional reads of the same word do not add to the mismatch count.

On new mismatches RAMzes saves a partial report at the next progress update. A partial report only covers the observations already saved. An abrupt freeze may prevent the last update from reaching disk.

In **History**, choose **Retest failed checks** and select 1, 3, 5 or 10 passes. Use the original size or automatic sizing up to 512 MiB. Physical pages may differ between runs. **Stop on first error** is available for manual tests and retests.

## RAMzes Boot Probe

RAMzes Boot Probe runs on UEFI x64 before Windows starts. **The 4 MiB limit is temporary and applies only to the experimental Boot Probe in v0.3.0.** This version uses a small buffer to test the diagnostic core and Hybrid interface under UEFI. A successful run covers only that buffer. For larger tests today, use the Windows app.

In the next version, **v0.4.0**, we plan to remove this limit and run a full test of all safely accessible RAM. Memory reserved by the firmware or in use by RAMzes will be excluded. The report will show how much memory was tested and why any regions were skipped.

![RAMzes Boot v0.3.0 test selection in QEMU with OVMF](docs/screenshots/ramzes-boot.en.png)

Use **1–3** or the arrow keys to select a mode, **Enter** to start, **L** to switch between English and Russian, and **Esc** to stop. Press **T** in the menu to use the text console. The unsigned EFI image may be blocked by Secure Boot.

[Build and run Boot Probe (Russian)](boot-probe/README.md) · [UEFI implementation](boot-probe/src/main.rs)

## Build from source

Install current stable Rust, Node.js 22.12+ and npm. On Windows use Developer PowerShell x64 with Visual Studio C++ Build Tools and Windows SDK. On Linux install MinGW-w64 with windres and run `rustup target add x86_64-pc-windows-gnu`.

**Windows x64 · PowerShell**

```powershell
.\build.ps1
```

**Linux · Cross-compile for Windows x64**

```sh
(cd frontend && npm ci) && sh build.sh
```

Both commands produce `dist/RAMzes.exe` and `dist/ramzes-cli.exe`. Keep WebView2Loader.dll alongside the GNU build.

Developer guides in Russian · [Product](PRODUCT.md) · [Architecture](docs/architecture.md) · [Testing](docs/testing.md) · [Roadmap](docs/roadmap.md)

[Third-party notices](THIRD_PARTY.txt)

## Previous version

[Go v0.2.1 for Windows x64 (ZIP)][download] · [SHA-256 for v0.2.1][checksum] · [Go source](https://github.com/FromGondvana/RAMzes/tree/f8e671344aa7eaf705c1c14e381152b23de184a0)

## Feedback

When reporting an issue, include your [RAMzes version](docs/screenshots/ramzes-about.en.png), Windows version, and test mode. Remove memory module serial numbers before sharing reports or screenshots.

[Telegram · @Olgardd](https://t.me/Olgardd) · [Gmail · KosenkoOleg.dev@gmail.com](mailto:KosenkoOleg.dev@gmail.com)

**KOS LAB · Oleg Kosenko**

[download]: https://github.com/FromGondvana/RAMzes/raw/9d8953b7e44e5e48fcd5a7c355e491a7612d2d90/RAMzes-v0.2.1-Windows-x64.zip
[checksum]: https://github.com/FromGondvana/RAMzes/blob/9d8953b7e44e5e48fcd5a7c355e491a7612d2d90/RAMzes-v0.2.1-SHA256.txt
[releases]: https://github.com/FromGondvana/RAMzes/releases
