<h1 align="center">Linux for the Motorola Razr Fold</h1>

<p align="center">Kernel, hardware documentation and flashing tools for running Linux on Motorola's foldable.</p>

<p align="center">
  <a href="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/checks.yml"><img src="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/checks.yml/badge.svg?branch=dev" alt="Checks"></a>
  <a href="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/kernel.yml"><img src="https://github.com/URunDEAD/linux-motorola-razr-fold/actions/workflows/kernel.yml/badge.svg?branch=dev" alt="Kernel"></a>
  <a href="https://github.com/URunDEAD/linux-motorola-razr-fold/releases/latest"><img src="https://img.shields.io/github/v/release/URunDEAD/linux-motorola-razr-fold?label=download" alt="Download"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-blue" alt="GPL-3.0"></a>
</p>

## Contents

| | |
|---|---|
| [`kernel/`](kernel) | Halium patches and configuration for Linux 6.12.38, compatible with the stock drivers |
| [`docs/device.md`](docs/device.md) | Hardware: displays, touch, pen, sensors, partitions |
| [`docs/safety.md`](docs/safety.md) | Read this before connecting a phone |
| [`tools/pfastboot`](tools/pfastboot) | `fastboot` limited to commands that cannot write to the phone |
| [`tools/kmicheck`](tools/kmicheck) | Checks that the stock drivers load on a rebuilt kernel |
| [`tools/lpextract`](tools/lpextract) | Extracts partitions from a `super` image |

## Device

| | |
|---|---|
| Model | Motorola Razr Fold (XT2651-1, `blanc`) |
| Processor | Qualcomm SM8845 |
| Memory and storage | 16 GB, 512 GB |
| Displays | 2484 × 2232 inside, 1080 × 2520 outside |
| Kernel | 6.12.38, Android 16 GKI |

## Download

The [latest release](https://github.com/URunDEAD/linux-motorola-razr-fold/releases/latest) has the kernel image, its configuration and
its source. The image is for building ports and is not a complete system.

## Building

Needs x86-64 Linux and about 15 GB of free space.

```bash
tools/fetch-kernel ~/blanc
```

```bash
tools/build-kernel ~/blanc
```

```bash
cargo run --release --manifest-path tools/kmicheck/Cargo.toml -- ~/blanc/out-blanc/Module.symvers kernel/stock-drivers.list
```

> [!CAUTION]
> Damaged boot firmware cannot be repaired with public tools. Start new kernels from memory, never switch slots, and never relock the
> bootloader with a modified system installed.

## Ports

- [Ubuntu Touch](https://github.com/URunDEAD/ubuntu-touch-motorola-razr-fold)

## Contributing

Open pull requests against `dev`. `tools/check` runs the tests locally. If the GitHub checks do not start
by themselves, maintainers can run `gh workflow run checks.yml --ref dev` and `gh workflow run kernel.yml --ref dev`.
A changed kernel is released after the merge to `main`.

## Licence

[GPL-3.0-or-later](LICENSE). The kernel patches are by the [Halium](https://halium.org) and [UBports](https://ubports.com) developers, GPL-2.0.

Not affiliated with Motorola or Google.
