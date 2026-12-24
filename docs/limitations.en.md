# What a memory test can tell you

**English** · [Русский](limitations.md) · [RAMzes](../README.md)

## Coverage

Windows controls physical page placement, paging, compression, and caching. RAMzes can test only the memory Windows allocates to it. Pages used by the kernel, devices, and other processes are outside that buffer. RAMzes does not pin pages or install a driver.

A clean result applies to the checks that finished. If a test stops early, check the number of completed steps. Even a complete run can miss intermittent faults and errors corrected by ECC.

## Mismatches

A reported offset identifies a location in the test buffer. It cannot tell you the physical address or which module to replace. The CPU, memory controller, temperature, and power supply can all affect stability.

If RAMzes finds a mismatch, save the report and repeat the test with the same settings. Confirm recurring errors with an independent bootable memory test. RAMzes leaves BIOS settings, frequencies, and voltages unchanged.

## Module details

The firmware supplies module information through Windows CIM. RAMzes reads the model from `PartNumber` and the slot from `DeviceLocator`. It displays `Speed` and `ConfiguredClockSpeed` as reported. These values alone cannot confirm an SPD or XMP profile. RAMzes marks unavailable fields when Windows cannot retrieve them.

## Memory pressure

RAMzes checks available memory and commit headroom every 250 milliseconds. Another program can consume memory between checks. Leaving a reserve reduces the risk of slowdowns, but Windows may still become unresponsive under heavy load. A sudden resource shortage or system crash can prevent the report from being saved.
