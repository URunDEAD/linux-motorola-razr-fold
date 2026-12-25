# Device facts

> **2026-12-24:** the test unit updated itself to `W3WB36.36-123-2` (patch 2026-08-01, bootloader `260804`) and now runs from slot `b`.
> The kernel commit is unchanged. Values below were read on `W3WB36.36-80-3` unless noted.

Read from one retail unit with `fastboot getvar all` on 2026-12-24. Per-device identifiers are left out.

| Item | Value |
|---|---|
| Model / product | XT2651-1 / `blanc` (`blanc_ge`), hardware PVTA |
| SoC | Qualcomm SM8845 1.0 |
| RAM / storage | 16 GB LPDDR5 / 512 GB UFS, 4 KiB logical blocks |
| Channel / CID | `reteu`, radio ROW / `0x0032` |
| Build | `motorola/blanc_ge/blanc:16/W3WB36.36-80-3/12d59-d14e27:user/release-keys` |
| Bootloader | `MBM-3.0-blanc_g-503d91a4dca5-260530` |
| Kernel | `6.12.38-android16-5-g1d46253471dd-ab15048002-4k` (GKI, 4 KiB pages) |
| Vendor base | `AU_LINUX_ANDROID_LA.VENDOR.16.2.0.R1.11.00.00.1277.138` |
| Inner panel | `csot_nt37900_809_2484x2232_dsc_cmd_v1` |
| Cover panel | `csot_nt37707_667_1080x2520_dsc_cmd_v3` |
| Slots | A/B; `a` active and successful; **`b` flagged unbootable** |
| Max download / sparse size | 805306368 / 268435456 bytes |

## Read from running Android (adb, unprivileged)

| Item | Value |
|---|---|
| SoC as reported by the kernel | machine `ALOR`, soc_id 685; `ro.board.platform` is `canoe` |
| Launch / vendor API | first API level 36, vendor API 202504 |
| Security patch | 2026-05-01 (system and vendor) |
| Verified boot | `orange` (unlocked) |
| Updates | Virtual A/B with compression and userspace snapshots |
| System partitions | erofs, read-only; `/data` and `/metadata` are f2fs |
| Vendor HALs | declared almost entirely as AIDL (152 AIDL entries, 4 HIDL) |
| Touch and pen | `goodix_brl_thp`, `synaptics_tcm2` loaded; `goodix_stylus_input` and `goodix_stylus_input1` |
| Fingerprint | `goodix_fod_mmi` loaded |
| Haptics | `qcom-hv-haptics` |
| Accelerometer / gyroscope | TDK icm4x6xx (display half), ST lsm6dsv |
| Compass / barometer / light | memsic mmc56x3x / Bosch bmp5 / sensortek stk3bfx and ams tcs3448 |
| Fold | hinge angle sensor (Motorola), `MotFlip_LID` input device |
| Camera HAL devices | 7 (ids 0-6), some may be logical |

## Stock kernel options Ubuntu Touch is likely to need

Off in the running kernel's `/proc/config.gz`: `SYSVIPC`, `POSIX_MQUEUE`, `PID_NS`, `USER_NS`, `CGROUP_PIDS`,
`CGROUP_DEVICE`, `DEVTMPFS`, `FHANDLE`, `AUTOFS_FS`, `TMPFS_POSIX_ACL`, `VT`, `SQUASHFS`, `SECURITY_APPARMOR`.
On: `NET_NS`, `UTS_NS`, `ANDROID_BINDERFS`, `OVERLAY_FS`, `VETH`, `BRIDGE`, `USB_CONFIGFS_NCM`, `MODVERSIONS`, `MODULE_SIG_PROTECT`.

So the stock kernel is not expected to host Ubuntu Touch. A rebuilt kernel must turn the needed options on
while still loading the vendor's prebuilt modules, which are checked against symbol versions.

## Touch and pen path

Both displays use the `goodix_thp` kernel driver (two interrupt threads on the phone). According to Motorola's published
source it hands raw frames to userspace, which returns finger and pen coordinates. On the phone two vendor services run
beside it: `com.motorola.hardware.display.touch-service` and `com.motorola.hardware.display.stylus-service`.
They live in the vendor partition. The Ubuntu Touch port keeps the stock vendor and runs them unchanged: touch works on the inner
display, the pen has not been tried by hand.
A route without the stock vendor would need a replacement, for which no public source has been found.

| Device | Range X / Y | Maps to |
|---|---|---|
| `gdix_input_agent`, `goodix_stylus_input` | 0-35711 / 0-39743 | inner display 2232x2484, 16 units per pixel, same axis order |
| `gdix_input_agent1`, `goodix_stylus_input1` | 0-17279 / 0-40319 | cover display 1080x2520, 16 units per pixel, same axis order |

All four report resolution 0. libinput needs a resolution to accept a tablet device, so the pen needs a fix or a helper.

UWB is present and working under Android (service ready, `/dev/spiuwb`), although no node was found in the published devicetree.
NFC uses an ST controller (`st21nfc`).
