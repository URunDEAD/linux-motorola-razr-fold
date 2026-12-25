<h1 align="center">Linux on the Motorola Razr Fold</h1>

<p align="center">
  <a href="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/checks.yml"><img src="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/checks.yml/badge.svg?branch=main" alt="Checks"></a>
  <a href="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/kernel.yml"><img src="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/kernel.yml/badge.svg" alt="Kernel build"></a>
</p>

<p align="center"><b>The part of a Linux port that does not depend on the system you put on top.</b><br>
A kernel that still loads the phone's own drivers, what is known about the hardware, and tools that refuse to break it.</p>

<p align="center">
  <a href="docs/device.md">Hardware</a> &nbsp;·&nbsp;
  <a href="docs/safety.md">Safety rules</a> &nbsp;·&nbsp;
  <a href="#build-the-kernel">Build the kernel</a> &nbsp;·&nbsp;
  <a href="https://github.com/URunDEAD/ubuntu-touch-motorola-razr-fold">Ubuntu Touch port</a>
</p>

---

## The idea

Motorola ships closed drivers that only load on a kernel with exactly matching symbol checksums. So this kernel starts from the
commit the phone runs, turns on what a normal Linux system needs, and is checked against every one of those drivers before it goes near a phone.

The check of this kernel against 764 of the phone's 765 stock driver files, as `kmicheck` prints it:

```text
1 modules, 5638 imports checked: 0 mismatched, 0 missing, 0 without version data
PASS
```

("1 modules" because the needs of all 764 are joined in [one list](kernel/stock-drivers.list).) The file left out is Android's Rust version of
binder, which cannot load; this kernel has the C version built in. On the phone the kernel was first started from memory, with no partition
flashed. It runs both stock Android and [Ubuntu Touch](https://github.com/URunDEAD/ubuntu-touch-motorola-razr-fold/blob/main/docs/evidence.md).

## The phone

| | |
|---|---|
| Model | Motorola Razr Fold, XT2651-1, codename `blanc` |
| Processor | Qualcomm SM8845, 16 GB memory, 512 GB UFS |
| Displays | 2484 × 2232 inside, 1080 × 2520 outside, touch and pen on both |
| Kernel | 6.12.38 (Android 16 GKI, 4 KiB pages), slots A and B |
| Vendor side | Android 16, kept as shipped |

More in [docs/device.md](docs/device.md): sensors, touch and pen path, kernel options, power key and hinge devices.

## Build the kernel

On x86-64 Linux with about 15 GB of free space. Nothing here talks to a phone.

```bash
tools/fetch-kernel ~/blanc
```

```bash
tools/build-kernel ~/blanc
```

```bash
cargo run --release --manifest-path tools/kmicheck/Cargo.toml -- ~/blanc/out-blanc/Module.symvers kernel/stock-drivers.list
```

The last line must say `PASS`. The same three steps run on GitHub for every change that goes to `main`, and the result can be
downloaded from the [kernel builds](https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/kernel.yml).

## What is in here

| | |
|---|---|
| [`kernel/`](kernel) | 23 patches on the stock commit, the options on top, and the list of what the stock drivers need |
| [`tools/pfastboot`](tools/pfastboot) | `fastboot` that can only read, restart and start from memory. Everything else is refused |
| [`tools/kmicheck`](tools/kmicheck) | Rust. Tells whether prebuilt drivers will load on a rebuilt kernel |
| [`tools/lpextract`](tools/lpextract) | Rust. Takes partitions out of a stock `super` image |
| [`tools/fetch-kernel`](tools/fetch-kernel), [`tools/build-kernel`](tools/build-kernel) | Pinned sources and toolchain, and the build |
| [`tools/build-baseline-kernel`](tools/build-baseline-kernel) | Builds the stock commit unchanged, to compare against |

## Ports that use this

| System | State |
|---|---|
| [Ubuntu Touch](https://github.com/URunDEAD/ubuntu-touch-motorola-razr-fold) | Runs, work in progress |

Starting another one? Add this repository as a submodule and read [docs/safety.md](docs/safety.md) first.

> [!CAUTION]
> There is no public way to repair this phone once its boot firmware is damaged. Start images from memory, never switch slots, and never
> lock the bootloader again while something other than the stock system is installed.

## Contributing

Changes go to `dev`. `main` only takes merges from `dev` that passed every check. `tools/check` runs the quick ones on your computer.
If GitHub does not start them by itself: `gh workflow run checks.yml --ref dev` and `gh workflow run kernel.yml --ref dev`.

## Licence

Our own files are under the [GNU General Public License, version 3](LICENSE) or later. The kernel patches come from the
[Halium](https://halium.org) and [UBports](https://ubports.com) developers and keep their authors and licence (GPL-2.0).

An independent project, not affiliated with Motorola or Google.
