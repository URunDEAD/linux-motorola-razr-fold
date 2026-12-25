# Safety rules

1. Use `tools/pfastboot`, never raw `fastboot`. It allows reads, reboots and RAM boots, and refuses everything else.
   A port's installer may write `userdata`, with every other partition write-protected, as the
   [Ubuntu Touch installer](https://github.com/URunDEAD/ubuntu-touch-motorola-razr-fold/blob/main/tools/install-ubuntu) does.
2. No storage writes until a stock package matching the installed build, or a verified copy of every partition that gets written, is on disk.
3. Never relock the bootloader while anything non-stock is installed.
4. Never erase or write bootloader, radio, calibration or identity partitions.
5. Never switch slots. After an update the other slot holds older boot firmware, which rollback protection may refuse to start.
   Being unable to start boot firmware is not recoverable with public tools.
6. Prefer images booted from RAM, because a power cycle returns to the installed system. This bootloader supports that.
7. Keep the battery well charged before any test.

`tools/test-pfastboot` checks the guard against a stub, without contacting a phone.

## Lesson: updates install themselves

The updater installed a system update in the background, and an ordinary restart activated it.
`ota_disable_automatic_update=1` did not stop it, and Android refuses to disable the updater app.
Keep the phone offline (`svc wifi disable; svc data disable`), and check `current-slot`, the bootloader version and
`snapshot-update-status` before every test. If the status is `snapshotted` or `merging`, let Android finish first.
