# Safety rules

1. Use `tools/pfastboot`, never raw `fastboot`. It allows reads, reboots and RAM boots, and refuses everything else.
2. No storage writes until a stock package matching the installed build is on disk and its checksums are verified.
3. Never relock the bootloader while anything non-stock is installed.
4. Never erase or write bootloader, radio, calibration or identity partitions.
5. Slot `b` is flagged unbootable on the test unit. It is not a fallback; do not switch to it.
6. Prefer images booted from RAM, because a power cycle returns to the installed system. Whether this bootloader supports that is untested.
7. Keep the battery well charged before any test.

`tools/test-pfastboot` checks the guard against a stub, without contacting a phone.
