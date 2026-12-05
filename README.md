# LPC54616 Peripheral Access Crate (PAC)

[![crates.io](https://img.shields.io/crates/v/lpc54616-pac.svg)](https://crates.io/crates/lpc54616-pac)
[![docs.rs](https://img.shields.io/docsrs/lpc54616-pac)](https://docs.rs/lpc54616-pac)
[![downloads](https://img.shields.io/crates/d/lpc54616-pac.svg)](https://crates.io/crates/lpc54616-pac)
[![license](https://img.shields.io/crates/l/lpc54616-pac.svg)](https://github.com/BogdanOlar/lpc54616-pac#license)

Low-level register access for the NXP LPC54616 (Cortex-M4F) microcontroller, written in Rust.
The code is generated from NXP's SVD file using [chiptool](https://github.com/embassy-rs/chiptool),
with a transform pipeline that cleans up names, merges duplicate blocks/fieldsets/enums and adds arrays.
Register layouts, access types and field names are checked against the UM10912 user manual (Rev 2.4) and
the NXP SDK. The priority peripherals for an Embassy HAL (SYSCON, CAN FD, USB, IOCON, GPIO, CTIMER, MRT,
FLEXCOMM, DMA, …) also have hand-written usage warnings.

The API is chiptool style: `lpc54616_pac::SYSCON.ahbclkctrlset0().write(|w| w.set_gpio0(true))`, with no ownership
and no `Peripherals::take()`. A HAL is expected to manage ownership.

Covers the LPC54616J256ET180, J512BD100, J512BD208 and J512ET100.

## Usage

```toml
[dependencies]
lpc54616-pac = "0.1"
```

Optional features:

- `rt`: interrupt vector table via `cortex-m-rt` (enabled by default)
- `defmt`: `defmt::Format` impls for all registers and enums

## Footguns

Registers whose obvious use is wrong (write-1-to-clear flags cleared by `modify()`, reads with side effects,
writes that are silently ignored, …) carry a **WARNING** paragraph in their docs. They are collected in
[`footguns.md`](https://github.com/BogdanOlar/lpc54616-pac/blob/main/footguns.md).

## Regenerating the PAC

The SVD file and the chiptool transforms live under
[`svd/`](https://github.com/BogdanOlar/lpc54616-pac/tree/main/svd) in the repository. Install
[`chiptool`](https://github.com/embassy-rs/chiptool) and [`form`](https://crates.io/crates/form), then run:

```sh
./update.sh
```

This regenerates `src/common.rs`, `src/lpc54616/` and `device-lpc54616.x`, then checks the crate.

## Documentation

- [LPC546xx datasheet](https://www.nxp.com/docs/en/data-sheet/LPC546XX.pdf)
- [UM10912 LPC546xx user manual](https://www.nxp.com/webapp/Download?colCode=UM10912)
- [ES_LPC546XX errata](https://www.nxp.com/docs/en/errata/ES_LPC546XX.pdf)

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/BogdanOlar/lpc54616-pac/blob/main/LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/BogdanOlar/lpc54616-pac/blob/main/LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

The register descriptions are generated from NXP's SVD file
([mcux-soc-svd](https://github.com/nxp-mcuxpresso/mcux-soc-svd)), and the POWER block's register map is taken
from the NXP MCUXpresso SDK. Both are © NXP under the BSD-3-Clause licence: see
[LICENSE-NXP](https://github.com/BogdanOlar/lpc54616-pac/blob/main/LICENSE-NXP) and
[`svd/README.md`](https://github.com/BogdanOlar/lpc54616-pac/blob/main/svd/README.md).

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
