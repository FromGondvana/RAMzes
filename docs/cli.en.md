# RAMzes in PowerShell

**English** · [Русский](cli.md) · [RAMzes](../README.md)

Open PowerShell in the folder containing `ramzes-cli.exe`. The CLI runs independently of the desktop app. Use `-help` to list options or `-version` to print the version.

## Examples

```powershell
.\ramzes-cli.exe -mode info
.\ramzes-cli.exe -mode quick
.\ramzes-cli.exe -mode standard -mib 256
.\ramzes-cli.exe -mode deep -mib 128 -fade 30
.\ramzes-cli.exe -mode custom -algorithms "Address Pattern,Moving Inversions,Bit Fade" -passes 2 -threads 2 -mib 256 -fade 10
.\ramzes-cli.exe -mode custom -algorithms "Modulo Pattern,March C-" -passes 3 -stop-on-error
.\ramzes-cli.exe -mode quick -continuous
.\ramzes-cli.exe -mode benchmark -threads 2 -mib 512 -rounds 5 -block 64 -csv bench.csv
```

The `info` command reports memory usage and installed modules. Module details depend on the firmware, Windows PowerShell, and CIM. Check for serial numbers before sharing the output.

## Options

| Option | Effect |
| --- | --- |
| `-mode` | Choose `quick` (default), `standard`, `deep`, `custom`, `benchmark`, or `info`. See [test presets](algorithms.en.md). |
| `-mib` | Buffer size in MiB. Zero selects up to 512 MiB, even in `standard` and `deep`. RAMzes rejects requests above the safe limit. |
| `-reserve` | Leave 1,024 to 1,048,576 MiB available for the system. Default 1,024 MiB. |
| `-threads` | From 1 to `max(1, min(32, available_parallelism() − 1))`. The default is the smaller of 4 and this limit. |
| `-algorithms` | Required for `custom`. Use exact algorithm names separated by commas, without duplicates. |
| `-passes` | Run the custom set 1 to 10,000 times. |
| `-stop-on-error` | End diagnostics after the first mismatch. The report retains one fault with status errors and exit code 1. Ignored for benchmarks. |
| `-continuous` | Repeat tests until Ctrl+C. The step count refers to the current pass. |
| `-fade` | Wait 1 to 86,400 seconds per Bit Fade pattern. The default is two 60-second waits per pass. |
| `-block` | Benchmark block size from 1 to 1,024 KiB. Default 64 KiB. |
| `-rounds` | Take an odd number of benchmark samples from 1 to 15. The default is 3. RAMzes reports the median. |
| `-csv` | Write to a new CSV file. If the file exists, RAMzes leaves it untouched and exits with code 2. |

RAMzes uses the smaller of available physical memory and the remaining Windows commit limit. The buffer may use up to 60% of that amount and must leave the reserve plus 256 MiB free. A benchmark requires at least 16 MiB and two blocks per thread. With one thread, RAMzes runs only the single-thread series.

## Read the results

RAMzes writes JSON to standard output and progress messages to standard error. Use PowerShell to extract a summary.

```powershell
$report = .\ramzes-cli.exe -mode quick | ConvertFrom-Json
$report.Description.EN
$report | Select-Object Status, Errors, Done, Steps
```

Check both `Status` and `Errors`. A run can stop before completion with zero mismatches. For benchmarks, inspect the `Results` array. See [Read the report](../README.md#read-the-report).

| Exit code | Meaning |
| --- | --- |
| `0` | Command completed successfully |
| `1` | RAMzes found mismatches, including any found before cancellation |
| `2` | Failed to start, run, or save output |
| `130` | Cancelled without finding mismatches |

Tests and benchmarks share the desktop app's [local history](../README.md#save-a-report). The first CSV row after the header summarizes the run. Subsequent rows contain measurements or mismatches. Keep `expected` and `actual` as text so the hexadecimal values stay intact.
