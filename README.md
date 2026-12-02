# LPC54616 Peripheral Access Crate (PAC)

Low-level register mappings for the NXP LPC54616 (Cortex-M4F) microcontroller, written in Rust.
The code is generated from NXP's SVD file using [chiptool](https://github.com/embassy-rs/chiptool),
with a transform pipeline that cleans up names, merges duplicate blocks/fieldsets/enums and adds arrays.

**Work in progress:** the transform pipeline is being built; names will change.

## Usage

```toml
[dependencies]
lpc54616-pac = "0.1"
```

Optional features:

- `rt` — interrupt vector table via `cortex-m-rt` (enabled by default)
- `critical-section` — `critical-section` impl (enabled by default)
- `defmt` — `defmt::Format` impls for all registers and enums
- `atomics` — `portable-atomic` based atomic accessors

## Regenerating the PAC

The SVD file and the chiptool transforms live under `svd/`. Install
[`chiptool`](https://github.com/embassy-rs/chiptool) and [`form`](https://crates.io/crates/form), then run:

```sh
./update.sh
```

This regenerates `src/common.rs`, `src/lpc54616/` and `device-lpc54616.x`, then checks the crate.

## Documentation

- [LPC546xx datasheet](https://www.nxp.com/docs/en/data-sheet/LPC546XX.pdf)
- [UM10912 LPC546xx user manual](https://www.nxp.com/webapp/Download?colCode=UM10912)
- [ES_LPC546XX errata](https://www.nxp.com/docs/en/errata/ES_LPC546XX.pdf)

The SVD file (`svd/LPC54616.xml`) is from NXP's
[mcux-soc-svd](https://github.com/nxp-mcuxpresso/mcux-soc-svd), BSD-3-Clause; see `svd/README.md`.

# License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://www.apache.org/licenses/LICENSE-2.0)

- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
