# lpc54616-pac: context for working on this repo

A chiptool-generated Peripheral Access Crate for the **NXP LPC54616** (Cortex-M4F, 180 MHz max). The job in this
repo is to **clean up the generated code** with chiptool transforms (`svd/LPC54616.yaml`), the way the user did for
`efm32xg-pac` and `sf32lb52-pac`, until the API is pleasant to write an Embassy-style HAL against.

## Why this crate exists

- The user is planning a **Rust + Embassy firmware** for the Waveshare USB-CAN-FD-B. The board has an
  **LPC54616J512BD100**. That firmware replaces the Zephyr one in `~/Workspace/Projects/zephyr-waveshare-usb-can-fd`.
- **Its consumer is `~/Workspace/Projects/lpc54616-hal`** (started 3 Dec 2026, path dependency; own CLAUDE.md).
  HAL needs that the PAC can't meet are fixed here with transforms.
- The planning notes, with the ecosystem check that led to this crate, are in
  **`/home/bogdan/Workspace/Doc/Wavweshare USB-CAN-FD-B/project/rust-embassy.md`**. Keep adding Rust/PAC findings
  there as well as here.
- Existing alternatives and why they're not used:
  - `lpc546xx-pac` 0.2.1 is svd2rust from 2022, unmaintained. Use it only as a cross-check for names and bit
    positions.
  - `nxp-pac` (embassy-rs) has no LPC546xx. If this crate turns out well, an `nxp-pac` contribution is a possible
    later step; keep naming compatible with embassy style where it's free.
- The PAC must serve the firmware first. Priority peripherals: **SYSCON** (PLL, PDRUNCFG, FLASHCFG, AHBCLKCTRL,
  CAN/USB1 clock dividers), **CAN0/1** (M_CAN), **USBHSD** (USB1 HS device), **IOCON**, **GPIO**, **CTIMER**/**MRT**
  (embassy-time driver), **FLEXCOMM/USART**, **EEPROM** (read-only use), **FMC**, **WWDT**.

## Layout

Modelled on `~/Workspace/Projects/efm32xg-pac`, the user's most recent PAC. Read its `svd/*.yaml` and git log for
style; `~/Workspace/Projects/sf32lb52-pac/transform/SF32LB52x.yaml` is another example.

| Path | What |
|---|---|
| `svd/LPC54616.xml` | NXP SVD, **never edited** (provenance, hash and licence in `svd/README.md`) |
| `svd/LPC54616.yaml` | **the chiptool transform pipeline: all fixes go here** |
| `update.sh` | regenerate: `gen-common` → `generate` (+ debug IR) → rustfmt → `form` → `src/lpc54616/`, then `cargo fmt` and 3× `cargo check` (host, no-default-features, thumbv7em all-features) |
| `src/lib.rs` | hand-written: `#![no_std]`, allows, `pub mod common`, includes `src/lpc54616/mod.rs` |
| `src/common.rs`, `src/lpc54616/`, `device-lpc54616.x` | **generated: never edit by hand** |
| `target/ir_lpc54616.yaml` | chiptool IR after the transforms (written by `update.sh`). Grep this to see block/fieldset/enum names and write regexes. |
| `build.rs` | copies `device-lpc54616.x` to OUT_DIR when `rt` is on |

## Workflow

1. Change `svd/LPC54616.yaml`.
2. Run `./update.sh`. It must end clean; the build had 0 warnings when this repo was created.
3. Review the result with `git diff --stat` and spot checks in `src/lpc54616/<block>.rs`, plus counts from the IR
   (python + yaml: blocks, fieldsets, enums per block).
4. Work one topic per change (one peripheral, or one kind of merge), as in the efm32xg-pac history: short
   imperative messages, often prefixed with the peripheral (`PRS: Group all ChCtrl registers into an array`).
   **Commit only when the user asks.**

### chiptool

- **Installed: chiptool 1.0, git rev `bcf538a`** (`cargo install --git https://github.com/embassy-rs/chiptool`).
- Transform syntax: read the source rather than guess. The cargo checkout under `~/.cargo/git/checkouts/` has been
  cleaned out; clone `https://github.com/embassy-rs/chiptool` at `bcf538a` and read `src/transform/` (one file per transform: `merge_blocks.rs`,
  `merge_fieldsets.rs`, `merge_enums.rs`, `make_register_array.rs`, `make_field_array.rs`, `rename*.rs`,
  `delete*.rs`, `add_registers.rs`, `add_fields.rs`, `modify_*.rs`, `find_duplicate_*.rs`, …). `mod.rs` lists the
  YAML tags.
- `!Add` takes IR keys in `kind/name` form (`fieldset/can::regs::Crel:`), not nested `fieldsets:` maps.
  `!AddRegisters` appends, so follow it with `!Sort` (it changed nothing else in this IR).
- Regexes in transforms are anchored by chiptool (`^…$` added), so don't write anchors. In `to:`, write `${1}_$2`, not
  `$1_$2`: the Rust regex crate reads `$1_` as a group named `1_` (empty), which gave "Duplicate use of new names". In a YAML flow map
  (`{ … }`), quote any value with `[`, `]` or `,`, including descriptions.
- `update.sh` deletes `src/lpc54616/` before `chiptool generate`: a transform error leaves the tree without it
  until the next good run.
- Doc text can't contain real line breaks: chiptool's `util::doc()` runs `respace()` (and `CleanDescriptions` collapses
  newlines). Usage warnings go after the description as `Desc.<br><br>**WARNING:** …`, which renders as a separate
  paragraph in rustdoc and in the VS Code hover.
- `form` 0.13 splits the generated `lib.rs` into modules.
- `rustfmt.toml` has `normalize_doc_attributes = true` (nightly-only; stable rustfmt prints a warning, harmless).

## Ground truth for names, layouts and semantics

- **UM10912** (user manual, Rev 2.4): `/home/bogdan/Workspace/Doc/Wavweshare USB-CAN-FD-B/project/doc/UM10912.pdf`.
  Use `pdftotext -layout` and grep, since it's 1149 pages. Chapter 35 is CAN FD (M_CAN).
- **Datasheet:** `.../project/doc/LPC546XX.pdf`. **Errata:** `.../project/doc/ES_LPC546XX.pdf`.
- **Bosch M_CAN User's Manual 3.3.1:** `.../project/doc/mcan_users_manual_v331.pdf`. A superset of the 3.2.1 core on
  the chip. UM10912 ch. 35 stands alone and doesn't refer to it, so NXP's register list wins: RWD (`0x14`) is left
  out on purpose, though `IR.WDI` stays because NXP documents it.
- **NXP SDK device header** (the same names NXP's C code uses):
  `~/Workspace/Projects/zephyrproject/modules/hal/nxp/mcux/mcux-sdk-ng/devices/LPC/LPC54000/LPC54616/LPC54616.h`
  (+ `LPC54616_features.h`). The SDK drivers there (`.../drivers/`) show how registers are actually used.
- **Zephyr firmware** that runs on the board: `~/Workspace/Projects/zephyr-waveshare-usb-can-fd`. Its
  `boards/waveshare/usb_can_fd_b/board.c` (clock setup) is the first consumer to keep in mind.
- **Real hardware**, read-only. The board is on a J-Link, so registers can be read while the Zephyr firmware runs:
  ```sh
  probe-rs read --chip LPC54616J512BD100 --protocol swd b32 <addr> <count-words>
  ```
  - Always pass `--chip`: auto-detection fails.
  - **Don't write registers or flash without asking** (flashing the board is pre-approved in the firmware repo, but
    not needed here).
  - Never touch the EEPROM (`0x40108000`) or the ECRP word in flash (`0x20`).

## State of the generated PAC (2 Dec 2026, first generation)

The starting transforms are `Sanitize`; deleting the Cortex-M core peripherals (ITM, SystemControl, SysTick, NVIC,
ETM, which `cortex-m` provides); `DeleteFieldsets useless`; and `CleanDescriptions`. Builds clean.

**IR counts:** 48 blocks, 766 fieldsets, 1694 enums. About 132k lines of Rust. After CAN/SYSCON/IOCON (3 Dec):
49 blocks, 561 fieldsets, 373 enums, about 62k lines. After PINT/GINT/INPUTMUX (3 Dec): 46 blocks, 544 fieldsets,
160 enums. After DMA/USB0: 553 fieldsets, 158 enums. After SPI/I2C: 549 fieldsets, 150 enums. After SCT: 512 fieldsets, 120 enums. After RTC/RIT/UTICK/CRC/ASYNC_SYSCON/OTPC: 512 fieldsets, 121 enums. After the generic pass: 46 blocks, 505 fieldsets, 119 enums.

**Where the bulk is:**
- **IOCON:** 192 registers (`pio00` … `pio531`), 192 fieldsets, **1334 enums**. That's 79 % of all enums and the
  biggest cleanup.
- syscon: 90 fieldsets, 38 enums.
- enet: 68 fieldsets.
- sct0: 63 fieldsets, 43 enums.
- can: 37 fieldsets.
- i2c / usart / spi / i2s: 30–50 enums each.

**Already right:**
- Derived peripherals share one block: `ctimer::Ctimer` ×5, `flexcomm::Flexcomm` ×10, `i2c`/`spi`/`usart` ×10,
  `i2s` ×2, `gint` ×2, `smartcard` ×2, **`can::Can` ×2**.
- The FLEXCOMM overlays (FLEXCOMMn, I2Cn, SPIn, USARTn, I2S0/1 at the same base) are separate blocks at the same
  address.

## Cleanup backlog (proposed order; agree with the user before big renames)

1. **CAN (`can::Can`):**
   - ~~Add the missing **CREL `0x00`, ENDN `0x04`, CUST `0x08`**~~ (done: `!Add` for the `Crel` fieldset,
     `!AddRegisters`, then `!Sort`; ENDN/CUST are plain `u32`). They're missing in
     both the SVD and UM10912. On the board: CREL = `0x32150320` = **M_CAN 3.2.1 (2015-03-20)**, ENDN =
     `0x87654321`.
   - ~~Check field names against Bosch~~ (done: all SVD names already match Bosch M_CAN 3.3.1). Also done:
     enums (`Lec` for PSR.LEC/DLEC, `Activity`, `NonMatchingFrames`, `TimestampSelect`, `TimeoutSelect`,
     `MessageStorageIndicator`, `TxPinControl`, `DataFieldSize`, `DebugMessageStatus`); the Bosch fields NXP omits,
     `TXFQS.TFFL` and `RXF1S.DMS`; one-bit-per-buffer field arrays (`ndat[2].nd(n)`, `txbrp.trp(n)`, `ar`, `cr`, `to`,
     `cf`, `tie`, `cfie`), and `ile.eint(n)`. Kept on purpose: NXP's wider `XIDFC.LSE`/`TXEFS.EFPI`; separate
     IR/IE/ILS fieldsets and RXF0x/RXF1x registers (Bosch names). Not checked against the `mcan` crate.
   - Access fixes and usage warnings on the register docs (re-added via `DeleteRegisters` + `AddRegisters`):
     `txbrp`/`txbto`/`txbcf`/`txfqs`/`rxf0s` are read-only per Bosch; W1C `ir`/`ndat` and W1S `txbar`/`txbcr` warn
     against `modify()`; `psr`/`ecr` warn about read side effects; the protected (Bosch `RP`) registers, `cccr` and
     `test` say when writes are ignored. Do the same audit (W1C, read side effects) for every peripheral.
   - Message RAM element layouts are not registers: they belong in the HAL, not here.
2. **SYSCON:** done:
   - SET/CLR registers are one write-only register per index with the target's fieldset (`ahbclkctrlset1()` →
     `Reg<Ahbclkctrl1, W>`); PDRUNCFG/PDSLEEPCFG/SET/CLR share `Pdruncfg0/1`; `pdruncfg0/1` are **read-only** in the
     PAC (UM10912: never write them; the SDK only reads them).
   - 18 `*clkdiv` registers share `Clkdiv`; `ahbclkdiv` keeps its own.
   - Clock select enums renamed (`MainclkselaSel` → `Mainclksela`), `UsbPllClock`/`AudioPllClock` → `…Output`.
   - Status registers `usb0/1clkstat`, `sys/usb/audpllstat` read-only; WARNINGs on `sysrststat` (W1C) and
     `bodctrl` (W1C status bits in a config register).
   - Field names (`*_rst`, `fc0_rst` vs `flexcomm0`, `pin_int0` vs `pint4`) left as NXP has them: the user's
     decision, the HAL hides them.
   - FROCTRL `trim`/`wrtrim`: "reserved" since UM10912 Rev 1.1 (2.4 is the latest), but the board has a factory
     trim there, so they stay, documented, and `froctrl` warns against `write()`. `Syspllclksel::WatchdogOscillator`
     removed (dropped in UM Rev 1.1). Erratum PLL.1 (P = 4) is for the HAL.
   - `Flashtim` gained `N6ClockCycles`..`N9ClockCycles` (values 5..8, UM10912 table 184; the SVD stops at 4). The
     HAL's 180 MHz needs 8 (9 clocks); board reads `0x801A` at 180 MHz under Zephyr and the HAL (3 Dec 2026).
   - Bool-like enums (`Enabled`/`Disabled`, sysrststat `Por`…) became bools in the generic pass (7).
3. **IOCON:** done: `iocon.pin(n)`, flat with n = port*32 + pin (user's choice over `port(p).pin(n)`: the HAL's AnyPin keeps a u8 index) with one superset
   fieldset `Pio` for pin types D/A/I (user's rule: all D fields, then A fields that don't overlap (none), then I fields that don't overlap (only `i2cslew`); I2CDRIVE/I2CFILTEROFF are WARNINGs on `slew`/`od`) and enums `Func`,
   `Mode`, `Digimode`, `Slew`; other one-bit fields are bools. Removed 192 fieldsets and 1334 enums. The SVD has
   P0_11/12 as type D; UM10912 and the data sheet say A (noted in the YAML comment).
4. **USBHSD:** done: all fieldsets rewritten from UM10912 ch. 39 (`!Add` replaces existing keys). Per-endpoint
   bits are field arrays indexed by the physical endpoint n = 2 * ep + IN (`intstat.ep_int(n)`, `inten.ep_int_en(n)`,
   `intsetstat.ep_set_int(n)`, `epskip.skip(n)`, `epinuse.buf(n)`, `epbufcfg.buf_sb(n)`, `eptoggle.toggle(n)`), all
   starting at bit 0. Enums `Speed`, `PhyTestMode`, `ErrCode`; `databufstart` got a fieldset; `eptoggle` read-only;
   ULPIDEBUG (0x3C, SVD only) deleted; WARNINGs on `devcmdstat`, `intstat`, `epskip`, `intsetstat`. Cross-checked
   against lpc55-pac (LPC55S69 SVD: same layout, no ULPIDEBUG, EPTOGGLE and LPM_REWP read-only, no FORCE_VBUS but
   a FORCE_FS at bit 21 the LPC546 UM doesn't have) and lpc55-hal (uses only DEVCMDSTAT/INTSTAT/INTEN/EPLISTSTART/
   DATABUFSTART; single buffering only). USB0 (FS device, same IP): done, see item 6.
5. **GPIO:** done: flat `b(n)`/`w(n)`, n = port*32 + pin (as `iocon.pin(n)`); port registers `dir`…`dirnot`
   stay per-port `u32` masks. WARNINGs on `pin`/`mpin` (read = levels), `set` (read = outputs), `dir` (races),
   no WARNING on `dirset/dirclr/dirnot`: UM and SDK say bits 31:29 are reserved, but the board set and cleared bit 30
   (P4_28/P4_30 have no pad on LQFP100, so port 4 pins 26..31 are safe for write tests).
   **CTIMER:** done: block and fieldsets rewritten from UM10912 ch. 17. Per-channel field arrays `ir.mrint(n)`/`crint(n)`,
   `mcr.mri/mrr/mrs(n)` (stride 3) and `mrrl(n)`, `ccr.capre/capfe/capi(n)` (stride 3), `emr.em(n)`/`emc(n)` (one `Emc`
   enum), `pwmc.pwmen(n)`; TCR/PWMC one-bit enums → bools; `Selcc` gained channel 3 (6, 7). WARNING on `ir`.
   **MRT:** done: module `mrt0` → `mrt` (peripheral still `MRT0`); blocks/fieldsets rewritten from UM10912 ch. 20, one-bit
   enums → bools, `irq_flag.gflag(n)`, `Mode::{Repeat, OneShot, OneShotStall}`. WARNINGs on `intval`, `stat`, `idle_ch`,
   `irq_flag`. Board: MODCFG = 0x184 (NOC/NOB are the counts, not UM's reset values 3/0x17).
   **FLEXCOMM/USART:** done: both blocks rewritten from UM10912 ch. 24/25. `intenclr`/`fifointenclr` share the SET
   fieldsets, `fifordnopop` shares `Fiford`, `fifowr` write-only; enums kept only for `Datalen`, `Paritysel`,
   `Stoplen`, `Clkpol`, `Syncmst`, `Persel` (31 one-bit enums → bools). WARNINGs on `cfg` (only CFG writable while
   disabled), `stat`, `fifostat`, `fiford`, `pselid`. Board: FC0 =
   Zephyr console USART at 115200 (12 MHz / 13 / 8).
   **SPI/I2C:** done (UM10912 ch. 26/27), USART style (`intenclr`/`fifointenclr` share the SET fieldsets, `fifordnopop`
   shares `Fiford`, `fifowr` write-only). SPI: `cfg.spol(n)`, `fifowr.txssel_n(n)`/`fiford.rxssel_n(n)` with
   `Ssel::{Asserted, NotAsserted}`, `Cpha::{CaptureOnFirst = 0, CaptureOnSecond = 1}` (the UM's Change/Capture invite
   the inverse; embassy-nxp's LPC55 driver looks inverted), `Master`, `Cpol`, `Spol`. I2C: `slvadr(n)` array, `Clocks`
   (merged SCL low/high), `Qualmode`, `Automatchread::{Write, Read}`, `Slvstate`, `Mststate`, `Hscapable`; `slvidx` a
   number. WARNINGs on `stat` (both), `spi::fifostat`/`fiford`, `i2c::mstctl` (not self-clearing start/stop),
   `slvctl` (erratum I2C.1), `monrxdat`. I2S overlay left for item 6.
   **SCT:** done (UM10912 ch. 16). Module `sct0` → `sct` (peripheral still `SCT0`). 8 inputs, 10 outputs/events/states/
   match registers: every mask is a field array of that length, `_l`/`_h` halves as two arrays (`limit.limmsk_l(n)`,
   `capctrl(i).capcon_h(n)`, `ev(n).state.statemsk(m)`, `out(n).set.set(m)`, `outputdirctrl.setclr(n)`, `res.ores(n)`,
   `config.insync(n)`, `input.ain/sin(n)`); register arrays `match_(i)`/`cap(i)`/`matchrel(i)`/`capctrl(i)`/`dmareq(i)`;
   `ev(n).state/ctrl`, `out(n).set/clr` (SDK names). Enums merged: `Bidir`, `Setclr`, `Conflict`, `Regmod`; `Clkmode`/`Cksel`/
   `Direction` variants shortened. 16-bit `_L`/`_H` register halves not modelled. WARNINGs on `ctrl`, `count`, `state`,
   `output`, `match_` (bus error unless halted), `evflag`/`conflag` (W1C). INSYNC is 8 bits per UM table/reset value
   (SVD/SDK: 4). Board test (SCT clock on briefly, restored): CONFIG resets to 0x0001_FE00, bits 18:1 all writable
   (INSYNC 8 bits confirmed); CTRL resets to 0x0004_0004.
   **RTC, RIT, UTICK, CRC, ASYNC_SYSCON, OTPC:** done (UM10912 ch. 19, 21, 23, 48, 7.5.101+, 46). Module `utick0` →
   `utick` (peripheral still `UTICK0`), `cfg.capen/cappol(n)` (`Cappol::{Rising, Falling}`), `capclr.capclr(n)`, `cap(n)`
   read-only. RTC `wake1khz` enum → bool; `CrcPoly` enum; ASYNC SET/CLR share their targets' fieldsets, write-only,
   `Sel` → `Asyncapbclksela`; OTPC ECRP from UM table 1048 + SDK (SVD's `jtag_disable` removed, `swd_disable_l/h`
   added), all OTPC registers read-only. WARNINGs: `rtc::ctrl`/`rit::ctrl` (W1C), `utick::stat` (any write clears),
   `utick::ctrl` (any write restarts), `rtc::count`/`rit::counter` (torn reads), `crc_engine::wr_data` (access size),
   ASYNC CTRL registers (use SET/CLR). Board: OTPC read with its clock on briefly (AHBCLKCTRL2 bit 12, restored):
   AESKEY 0, ECRP = 0x8000_0001 (undocumented bits 0/31 set, SWD works: the SVD's bit-31 JTAG_DISABLE is wrong), USER0/1 0.
   OTP fuses are programmed only through the ROM API (12 MHz system clock, VDD 2.7-3.6 V): never call it from here.
   The other five weren't read (clock-gated).
   **WWDT:** done: rewritten from UM10912 ch. 18, MOD enums → bools, `feed` write-only; WARNINGs on `mod_` (set-once bits,
   W0C `wdtof` vs W1C `wdint`), `tc` (wdprotect) and `feed` (no WWDT access between 0xAA and 0x55).
   **FMC:** done: signature generator only (wait states are SYSCON FLASHCFG); `fmstatclr` shares `Fmstat`, WARNINGs on
   `fctr`/`fbwst` (reserved bits non-zero). **EEPROM:** done: controller block rewritten from UM10912 ch. 47, the six
   interrupt registers share `Int` (`prog_done`), enums `Cmd::EraseProgram` and `Autoprog`; WARNINGs on `cmd` and
   `wstate`. EEPROM controller registers weren't read on the board (CLAUDE.md rule).
   **PINT/GINT/INPUTMUX:** done (UM10912 ch. 12, 14, 11). PINT: per-interrupt field arrays (`isel.pmode(n)` with
   `Pmode::{Edge, Level}`, `ienr.enrl(n)`, `ienf.enaf(n)`, `rise.rdet(n)`, `fall.fdet(n)`, `ist.pstat(n)`,
   `pmctrl.pmat(n)`, `pmsrc.src(n)` as u8, `pmcfg.prod_endpts(n)` (7) / `cfg(n)` with one `Cfg` enum); SIENR/CIENR
   share `Ienr`, SIENF/CIENF share `Ienf`, write-only. WARNINGs on `ienr`/`ienf` (races), `rise`/`fall` (W1C), `ist`
   (write 1 toggles the active level in level mode), `pmctrl`, `pmsrc`/`pmcfg` (writes erase sticky edges). GINT:
   `Trig::{Edge, Level}`, WARNING on `ctrl` (W1C `int`); `port_pol/port_ena` stay u32. INPUTMUX: enums `Sct0Input`,
   `DmaTrigger` (both with `None` = 0x1F), `FreqmeasClock` (REF/TARGET share `Freqmeas`); `pintsel.intpin` and
   `dma_otrig_inmux.inp` stay numbers. Board write test (INPUTMUX clock on, write/read back, restored): PINTSEL.INTPIN
   is 7 bits (reset 0x7F = none), FREQMEAS CLKIN 4 bits (reset 0xF = `FreqmeasClock::None`), not UM10912's 8/5 bits;
   SCT0/DMA muxes are 5 bits as documented. PMCFG resets to 0xDB6D_B600 (all slices `ConstantZero`), not 0.
   **DMA:** done (UM10912 ch. 15). Module `dma0` → `dma` (peripheral still `DMA0`); shared registers lose the `0` (as
   the SDK's `COMMON[0].X`) and become per-channel field arrays (`enableset.ena(n)`, `inta.ia(n)`, `busy.bsy(n)`, …,
   n = 0..29); `enableclr`/`intenclr` share `Enable`/`Inten`, write-only; `srambase` a plain u32; `Srcinc`/`Dstinc` →
   one `Increment`. WARNINGs on `enableset`/`intenset` (reads return enables), `errint`/`inta`/`intb` (W1C), `xfercfg`
   (live `xfercount`). The user chose this over nxp-pac names (embassy-nxp's LPC55 DMA driver, same IP, uses
   `enableset0().set_ena(1 << ch)`); its `src/dma/lpc55.rs` and `src/pint.rs` are still good HAL references.
   **USB0** (FS device): done (UM10912 ch. 37), rewritten with USBHSD's field names and arrays (10 physical endpoints,
   no force_vbus/speed/phy_test_mode), `epliststart.ep_list` 24 bits, `databufstart.da_buf` 31:22, own copy of `ErrCode`,
   same WARNINGs as USBHSD. Board write test (USB0D clock on briefly, restored): INFO = 0x0105_0000 (major 1, minor 5;
   UM10912 says 0x0501_0000), `err_code` writable so `info` stays RW, field widths as in UM10912, undocumented word at
   0x30 = 0xE8 (left out). USBHSD's `info` is read-only in the PAC (UM10912 overview: RO) though its `err_code` is
   also listed R/W: untested, USB1 is Zephyr's live link.
6. Peripherals the firmware doesn't use: generic pass done (not full UM rewrites). I2S: Flexcomm FIFO registers as USART/SPI,
   `pstat` shares `Stat`, `id` moved from the SVD's 0x1DFC to 0xFFC, WARNINGs on `stat`/`pstat`/`fifostat`/`fiford`. Modules
   `adc0`/`dmic0`/`spifi0` → `adc`/`dmic`/`spifi` (peripherals keep the 0). ADC: `inten.adcmpinten(n)`,
   `chan_thrsel.ch_thrsel(n)`, `flags.thcmp(n)`/`overrun(n)`, `thr_low(n)`/`thr_high(n)`, WARNINGs on `flags` (W1C) and
   `dat`/`seq_gdat` (reads clear flags). DMIC: `Preaccoef` shared, `chanen.en_ch(n)`. SPIFI: CMD/MCMD share `Fieldform`/
   `Frameform`. USBFSH: `hcinterruptdisable` shares `Hcinterruptenable`. ENET, EMC, SDIF, SMARTCARD, USBHSH: no exact
   duplicates, left as generated (their W1C/read-side-effect audit is still open: do it if one of them gets used).
7. Generic passes:
   - ~~Flag-like one-bit enums → bools~~ (done: 63 `!DeleteEnumsWithVariants` patterns, one per variant pair, before
     `!Sort`; 323 → 171 enums). Kept: pairs where both values are choices (Low/High, Master/Slave, edges, …) and
     those whose field description doesn't say what `true` means (Reset/Normal, Up/UpDown, …): revisit per peripheral.
   - Won't fix (user decision): the "LPC5411x …"/"LPC5460x …" prefixes in block and peripheral descriptions, left over
     from older SVDs. Harmless; don't add transforms just to fix another controller's name in a description.
   - ~~Rename SVD typos~~ (done): the odd spellings (`mac_pmt_crtl_stat`, `mac_wd_timerout`, `d_prftch_dis`,
     `ap_fs_dev_clk`, …) are NXP's own names in UM10912 and the SDK, kept so the manual stays greppable. The one real
     defect was chiptool's snake-casing of ENET's array prefixes: `dma_ch(n).dma_c_hx_ctrl()` → `dma_ch(n).ctrl()`,
     `mtl_queue(n).mtl_tx_qx_op_mode()` → `tx_op_mode()`, fieldsets `DmaCHx*` → `DmaCh*`, `Mtl(Tx|Rx)Qx*` → `Mtl(Tx|Rx)q*`.
     Description typos in untouched blocks: not chased.

**POWER** (3 Dec 2026, user asked for the full known block, since others may extend the HAL): undocumented core
voltage block at `0x4002_0000`, added with `!Add` + `!AddPeripherals` from the SDK's `fsl_power.c` (BSD-3-Clause,
credited in `svd/README.md`). `vdctrl(n)` (VD1..VD6) with enum `VoltageLevel::{V0650 … V1400}` (user's choice
over a plain number), `lpctrl` (u32, fields unknown), `pwrswack` (read-only, bank acks `sramx`…`rom`),
`mreg_vdok` (read-only, `vd_ok(n)`/`vd_ok_load(n)`: two bits per domain, inferred from the board; the SDK names only
bits 5 and 9). Board reads are in the YAML comment. Undocumented words 0x20..0x34 (read 9), 0x44, 0x48, 0x50 left out.

## footguns.md

`footguns.md` (crate root) lists every register footgun found so far, grouped by kind (W1C,
W1S, read side effects, `write()` clobbering, races, ignored writes, wrong access, bad enum values, sequencing).
Add to it whenever a peripheral's audit finds one.

## How the user likes to work

- Short, practical steps; explain what a transform does and show the before/after names it produces.
- The user writes PACs this way regularly and knows chiptool. Propose transforms and let them steer naming.
- English for docs and comments. Keep this file current: update "State" and the backlog as things get done.
