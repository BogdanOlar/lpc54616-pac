# Footguns

Register behaviour on the LPC54616 that breaks code that looks correct, grouped by kind. The PAC column says
what this crate does about it:

- **enforced:** the PAC's access type (or a removed enum variant) makes the wrong use a compile error.
- **warned:** the accessor's doc has a `**WARNING:**` paragraph, which shows on hover.
- **noted:** a plain note in the accessor's doc.
- **HAL:** the PAC can't express it; the HAL has to get it right.

Sources: UM10912 Rev 2.4 (the latest), Bosch M_CAN User's Manual 3.3.1, ES_LPC546XX errata, the NXP SDK, and
reads on the board.

Background: chiptool's `modify(f)` reads the whole register, applies `f` and writes the whole register back. It
isn't atomic. `write(f)` starts from all zeros, not from the register's current contents. Every read is 32 bits
wide, including reads by a debugger memory view or RTT dump.

## 1. Write-1-to-clear: `modify()` clears every other pending flag

Safe pattern: `write()` with only the bits to clear.

| Register | Notes | PAC |
|---|---|---|
| `can::ir` | Lost interrupts (TC, RF1N, BO…). | warned |
| `can::ndat(n)` | Unread dedicated Rx buffers are never read. | warned |
| `syscon::sysrststat` | Other reset-cause flags are lost. | warned |
| `syscon::bodctrl` | Mixed: configuration plus two W1C flags, `bodrststat` and `bodintstat`. Changing a BOD level with `modify()` clears a pending BOD flag, unless the closure sets both to `false`. | warned |
| `usbhsd::devcmdstat`, `usb0::devcmdstat` | Mixed: configuration plus four W1C flags, `setup`, `dcon_c`, `dsus_c` and `dres_c`. A `modify()` that sets `dcon` clears a pending bus reset or SETUP flag unless the closure sets all four to `false` (the SDK masks them the same way). lpc55-hal gets this wrong: its svd2rust `modify()` writes them back, so `set_address` or clearing `dres_c` also clears a pending `setup`. | warned |
| `usbhsd::intstat`, `usb0::intstat` | Lost endpoint, frame or device interrupts. | warned |
| `ctimer::ir` | Lost match or capture interrupts (and, for MR0/MR1, their DMA requests). | warned |
| `mrt::irq_flag` | Lost interrupts of other channels. | warned |
| `mrt::channel(n).stat` | `intflag` and `inuse` are both W1C; `modify()` clears a pending interrupt or releases the channel. (The SDK's `MRT_ReleaseChannel` writes `~INTFLAG` instead of masking: harmless, but don't copy it.) | warned |
| `usart::stat` | Mixed: read-only state (`rxidle`, `txidle`, `cts`, `txdisstat`, `rxbrk`) plus seven W1C flags. | warned |
| `usart::fifostat` | `txerr`, `rxerr` W1C; the rest read-only. | warned |
| `spi::stat` | `ssa`, `ssd` W1C; writing 1 to `endtransfer` ends the current transfer. A `modify()` clears both flags, and ends a transfer if `endtransfer` reads 1 (it does until the transmitter is idle). | warned |
| `spi::fifostat` | `txerr`, `rxerr` W1C; the rest read-only. | warned |
| `i2c::stat` | Mixed: read-only state (`mstpending`, `mststate`, `slvpending`, `slvstate`, `slvidx`, `slvsel`, `monrdy`, …) plus seven W1C flags (`mstarbloss`, `mstststperr`, `slvdesel`, `monov`, `monidle`, `eventtimeout`, `scltimeout`). | warned |
| `wwdt::mod_` | `wdint` is W1C, but `wdtof` is **write-0-to-clear**: `modify()` clears a pending warning interrupt, `write()` clears the time-out flag (the only record of a watchdog reset besides SYSRSTSTAT). | warned |
| `pint::rise`, `pint::fall` | Edges detected on other pin interrupts are lost. | warned |
| `gint::ctrl` | Mixed: `comb`/`trig` configuration plus the W1C `int`. A `modify()` of the configuration clears a pending group interrupt; a `write()` that clears `int` must repeat `comb` and `trig`. | warned |
| `dma::errint`, `dma::inta`, `dma::intb` | Lost completion or error interrupts of other channels. | warned |
| `sct::evflag` | Lost event interrupts of other events. | warned |
| `sct::conflag` | `ncflag(n)` W1C (lost conflict flags); `buserrl`/`buserrh` record the last bus error. | warned |
| `rtc::ctrl` | Mixed: configuration plus the W1C `alarm1hz` and `wake1khz`. A `modify()` of the configuration clears a pending alarm or wake-up unless the closure sets both to `false`. | warned |
| `rit::ctrl` | Mixed: configuration plus the W1C `ritint`. | warned |
| `utick::stat` | **Any** write clears `intr`, whatever the value; a `modify()` does too. | warned |
| `i2s::stat`, `i2s::secchannel(n).pstat` | `slvfrmerr` W1C, the rest read-only. | warned |
| `i2s::fifostat` | `txerr`, `rxerr` W1C; the rest read-only. | warned |
| `adc::flags` | `thcmp(n)` W1C, and `seqa_int`/`seqb_int` in end-of-sequence mode; the overrun bits mirror the data registers. | warned |

## 2. Write-1-to-request: `modify()` repeats pending requests

Safe pattern: `write()` with only the bits to request.

| Register | Notes | PAC |
|---|---|---|
| `can::txbar` | If preempted while a frame finishes, that buffer is sent twice. | warned |
| `can::txbcr` | If the buffer was refilled and added in between, the new frame is cancelled. | warned |
| `usbhsd::epskip`, `usb0::epskip` | The hardware clears the bit when the skip is done. A `modify()` that reads a pending skip writes it back and can skip the next buffer too. UM10912 doesn't say whether writing 0 cancels a pending skip. | warned |
| `usbhsd::intsetstat`, `usb0::intsetstat` | Reads return INTSTAT, so `modify()` sets again every flag pending at its read, including one an ISR cleared in between. | warned |
| `usart::intenset`, `usart::fifointenset` | Reads return the enables, so `modify()` re-enables anything another context just disabled through the CLR register. | noted |
| `spi::intenset`, `spi::fifointenset`, `i2c::intenset` | Same as USART. | noted |
| `i2c::mstctl` | `mststart` and `mststop` are not self-clearing: a `modify()` (read, OR in `mstcontinue`) repeats the last Start or Stop. Always `write()` the complete value. | warned |
| `gpio::set(p)` | Reads return the output bits, so `modify()` sets again every output that was high at its read, undoing a `clr()` from another context in between. | warned |
| `dma::enableset`, `dma::intenset` | Reads return the enables, so `modify()` re-enables every channel (or interrupt) another context disabled through `enableclr`/`intenclr` in between. | warned |

## 3. Reading changes the register

Safe pattern: read once per event into a local, take the fields from there.

| Register | Side effect of a read | PAC |
|---|---|---|
| `can::psr` | `lec` and `dlec` become `NoChange`; `pxe`, `rfdf`, `rbrs` and `resi` are cleared. `psr().read().bo()` also throws away the last error code. | warned |
| `can::ecr` | `cel` is cleared. | warned |
| `mrt::idle_ch` | With `modcfg.multitask` set, a read reserves the returned channel (sets its `inuse`). A debugger view of the register does the same. | warned |
| `usart::fiford` | Every CPU read pops a character, `fiford().read().rxdata()` and a second read for the error flags lose data. Debugger reads don't pop while `fifocfg.popdbg` = 0; `fifordnopop` never pops. | warned |
| `spi::fiford` | Same as USART: every CPU read pops an entry (data, `rxssel_n`, `sot` come from the same read). | warned |
| `i2s::fiford` | Every CPU read pops the FIFO. | warned |
| `adc::dat(n)`, `adc::seq_gdat(n)` | A read clears `datavalid` and `overrun` (and the mirrored FLAGS bits; `seqn_int` in end-of-conversion mode). A debugger view of the ADC eats results. | warned |
| `i2c::monrxdat` | A read clears `stat.monrdy`, a debugger view included. | warned |

## 4. `write()` destroys bits that must keep their value

Safe pattern: `modify()`, or the SET/CLR registers.

| Register | Notes | PAC |
|---|---|---|
| `syscon::froctrl` | Boot code loads the factory trim into `trim[13:0]` (undocumented since UM10912 Rev 1.1; the board reads `0x1764`) and `freqtrim`. A `write()` zeroes both and the FRO runs off frequency. | warned |
| `mrt::channel(n).intval` | Every write acts: a non-zero `ivalue` starts an idle channel, `load` (write-only, reads 0) reloads at once. `modify()` writes the old interval back and restarts an idle channel; use `write()`. | warned |
| `syscon::pdruncfg0/1` | UM10912: never write them, because reserved bits must keep their reset values. Use `pdruncfgsetN` (power down) and `pdruncfgclrN` (power up). | enforced (read-only in the PAC, although the hardware accepts writes) |
| `fmc::fctr`, `fmc::fbwst` | Reserved bits are non-zero and must keep their value (board: FCTR `0x0002_0005`, FBWST `0x0000_C005`, the reset values). `write()` zeroes them. | warned |
| `usbhsd::devcmdstat`, `usb0::devcmdstat` | Writing `dsus = 0` while suspended signals remote wake-up (`lpm_sus = 0` likewise in LPM suspend), so a `write()` wakes the host, even one it didn't allow to. | warned |
| `dma::channel(n).xfercfg` | `xfercount` counts down live and reads `0x3FF` when done: a `modify()` (e.g. to set `cfgvalid`, as the SDK's `DMA_SetChannelConfigValid` does) writes the live count back; after completion that is `0x3FF` = 1024 transfers. Write the whole configuration while the channel isn't active. | warned |
| `utick::ctrl` | Every write restarts the interval, `modify()` included. | warned |

## 5. Shared registers: `modify()` races

Another context's change between the read and the write is lost. Safe pattern: the SET/CLR registers, e.g.
`ahbclkctrlset1().write(|w| w.set_mcan0(true))`, or a critical section.

| Register | PAC |
|---|---|
| `syscon::ahbclkctrlN`, `presetctrlN`, `starterN` | noted |
| `usbhsd::devcmdstat`, `usb0::devcmdstat` (`dsus`: a `modify()` that reads 0 and writes 0 after the device suspended signals remote wake-up; no way around it, the SDK has the same race) | warned |
| `usbhsd::epinuse`, `usb0::epinuse` (the hardware toggles the bits of double-buffered endpoints) | noted |
| `gpio::dir(p)` (use `dirset`/`dirclr`; they work for all 32 bits despite UM10912, see below) | warned |
| `pint::ienr`, `pint::ienf` (use `sienr`/`cienr`, `sienf`/`cienf`) | warned |
| `async_syscon::asyncpresetctrl`, `asyncapbclkctrl` (use the SET/CLR registers) | warned |

## 6. Writes silently ignored

| Register | Condition for writes to take effect | PAC |
|---|---|---|
| `can::` `dbtp`, `nbtp`, `tscc`, `tocc`, `tdcr`, `gfc`, `sidfc`, `xidfc`, `xidam`, `rxf0c`, `rxbc`, `rxf1c`, `rxesc`, `txbc`, `txesc`, `txefc` | `CCCR.CCE = 1` and `CCCR.INIT = 1` | noted |
| `sct::ctrl` (all but `stop_l/h`, `halt_l/h`) | The counter is halted: set `halt` first, change the rest in a second write. `clrctr` only while halted. | warned |
| `can::test` | Also `CCCR.TEST = 1` | noted |
| `usart::` all but `cfg` | While `cfg.enable` = 0 only CFG is writable (UM10912 25.6.1): configuring BRG, CTL etc. before enabling is silently lost. Write CFG with enable = 1 first. | warned (on `cfg`) |
| `can::cccr` | NISO, TXP, EFBI, PXHD, BRSE, FDOE and DAR are writable, and TEST, MON and ASM only settable, while CCE = INIT = 1; CCE only while INIT = 1. INIT takes effect after clock-domain synchronisation: read it back before writing it again. | noted |
| `wwdt::mod_` | Changes take effect only after a feed. `wden`, `wdreset`, `wdprotect`, `lock` are set-once: writing 0 does nothing. | warned |
| `wwdt::tc` | Values below 0xFF load 0xFF. | noted |
| `eeprom::wstate`, `eeprom::clkdiv` | `wstate.lck_parwep` = 1 makes both read-only, including the lock bit itself (until reset). | warned |

## 7. Read-only, but RW in the SVD

Writes do nothing, so a "clear" or "set" silently has no effect.

| Register | PAC |
|---|---|
| `can::` `txbrp`, `txbto`, `txbcf`, `txfqs`, `rxf0s` (per Bosch) | enforced |
| `syscon::` `usb0clkstat`, `usb1clkstat`, `syspllstat`, `usbpllstat`, `audpllstat` (per UM10912) | enforced |
| `usart::fifowr` (write-only per UM10912) | enforced |
| `spi::fifowr` (write-only per UM10912) | enforced |
| `i2c::timeout.tomin` (fixed 0xF) | documented |
| `usbhsd::eptoggle`, `usb0::eptoggle` (per UM10912 and the SDK) | enforced |

## 8. Values the SVD and SDK offer that the hardware doesn't support

| Field | Notes | PAC |
|---|---|---|
| `syscon::syspllclksel.sel` = 2, watchdog oscillator | Removed as a PLL source in UM10912 Rev 1.1. The SDK still has `kWDT_OSC_to_SYS_PLL`. | enforced (variant removed) |
| `otpc::ecrp.jtag_disable` (bit 31, SVD: "1 => Disable SWD/JTAG") | Not in UM10912 or the SDK, and wrong: the board's ECRP reads `0x8000_0001` (bits 0 and 31 factory-set, undocumented) with SWD working. The real SWD disable bits are `swd_disable_l` (3, no effect alone) and `swd_disable_h` (10), missing from the SVD. | enforced (field removed, bits added) |
| `i2s::id` at 0x1DFC (SVD) | Outside the 4 KB Flexcomm; UM10912 table 499 puts it at 0xFFC like the other Flexcomm functions. | enforced (moved to 0xFFC) |

## 9. Meaning depends on the pin or the access, or is inverted

| Register | Notes | PAC |
|---|---|---|
| `iocon::pin(n)` | One fieldset for all pin types: type D's fields, plus `i2cslew` (bit 6) from type I. On type I pins (P0_13, P0_14, P3_23, P3_24) bit 10 `slew` is I2CDRIVE (`Fast` = 20 mA) and bit 11 `od` is I2CFILTEROFF; they have no `mode`. Type A pins have no `slew` (bit 10 reserved). The HAL must know each pin's type. The SVD gets P0_11/P0_12 wrong (type D); UM10912 and the data sheet say type A. | warned (on `slew`/`od`) |
| `iocon::pin(n).od` on type I pins | I2CFILTEROFF (I2CFILTER in the SVD/SDK): `true` **disables** the I2C glitch filter, the same sense as `filteroff`. | warned |
| `iocon::pin(160..191)` | Only PIO5_0..10 exist (`pin(160..170)`); `pin(171..191)` are reserved. On the 100-pin package many more pins don't exist (data sheet table 4). | noted |
| `gpio::pin(p)`, `gpio::mpin(p)` | Reads return pin levels, writes load output bits. `modify()` copies the level of every input or externally driven pin into its output bit. Read output bits from `set(p)`. | warned |
| `gpio::dirset/dirclr/dirnot(p)` | UM10912 marks bits 31:29 reserved and the SDK masks them (`0x1FFFFFFF`), but on the board DIRSET4/DIRCLR4 set and cleared bit 30 (P4_30, no pad on LQFP100). The PAC documents all 32 bits. DIRNOT untested. | noted (YAML comment) |
| `pint::ist` | Writing 1 clears the edge detection of an **edge-mode** interrupt, but **toggles the active level** (`ienf`) of a **level-mode** one. A `modify()`, or a clear-all `write()`, flips the level of every requesting level interrupt. The SDK writes only edge-mode bits. | warned |
| `pint::ienf` | Falling-edge enable in edge mode, active level (`true` = HIGH) in level mode, per `isel.pmode(n)`. `ienr` likewise: rising-edge enable or level enable. | noted |
| `sct::out(n).set/clr` | With `outputdirctrl.setclr(n)` = `LReversed`/`HReversed`, set and clear swap while that counter counts down. | documented |
| `sct::config.insync` | 8 bits (inputs 0..7), as UM10912's bit table and reset value 0x0001_FE00 say; the SVD and SDK (mask 0x1E00) have only 4, and UM10912's text says "bit 12 = input 3, all other bits reserved". Board: CONFIG resets to 0x0001_FE00 and bits 13..16 are writable (all of 18:1 read back). | enforced (8 bits) |
| `crc_engine::wr_data` | 8-, 16- and 32-bit writes feed 8, 16 or 32 bits. The PAC always writes 32 bits, so `write_value(b as u32)` feeds a byte plus three zero bytes. Feed bytes through a `u8` pointer. | warned |
| `spi::cfg.cpha` | UM10912/SVD/SDK call 0 "Change" and 1 "Capture", but 0 **captures on the first edge** (modes 0/2). The PAC renames them `CaptureOnFirst` = 0 / `CaptureOnSecond` = 1. embassy-nxp's LPC55 driver maps `CaptureOnFirstTransition` to `Cpha::Capture` (1), apparently inverted. | enforced (renamed) |
| `spi::fifowr.txssel_n(n)`, `spi::fiford.rxssel_n(n)` | `Asserted` = 0, whatever the pin polarity (`cfg.spol(n)`); "_N" is not the pin level. | enforced (enum) |
| `i2c::slvadr(n).sadisable` | `true` = address **disabled**; resets to 1, so a `write()` of only `slvadr` enables the address, a `modify()` that sets only `slvadr` leaves it disabled. | documented |

## 10. Sequencing the HAL has to get right

| Where | Notes |
|---|---|
| `syscon::*clkdiv` | `halt` is set at reset for most dividers, so a `write()` that only sets `div` also starts the divider. To change a divider's source without a glitch: set `halt`, switch the source, clear `halt`. After changing `div`, wait for `reqflag` to clear, **but only with a running source**: the change completes on the divider's input clock, and most peripheral clock selects (CLKOUTSELA, SPIFICLKSEL, ADCCLKSEL, USB0/1CLKSEL, FCLKSELn, MCLKCLKSEL, FRGCLKSEL, DMICCLKSEL, SCTCLKSEL, SDIOCLKSEL) reset to 0x7 = none, so `reqflag` set then never clears. Select the source first. Found on the board, 4 Dec 2026 (USB1CLKDIV read `0x8000_0000` in a hung wait; the SDK writes the divider first but never waits). Warned on `reqflag`. |
| `syscon::froctrl` | Don't change `trim` or `freqtrim` while `usbclkadj = 1`. |
| System PLL and audio PLL | Erratum PLL.1: a P-divider of 4 can give the wrong output frequency. Avoid P = 4. |
| `async_syscon::*`, `CTIMER3`/`CTIMER4` | Any access (even a read) while SYSCON `asyncapbctrl.enable` is 0 (its reset value) stalls the bus; a debugger then gets WAIT/FAULT. Set `asyncapbctrl.enable` first. Found on the board, 3 Dec 2026. |
| `power::vdctrl(n)` | Core voltages for the clock: raise them (and set `syscon::flashcfg` wait states) **before** raising the system clock; lower them only **after** lowering it. Tables in the register doc (SDK `POWER_SetVoltageForFreq`). |
| `power::mreg_vdok` | After clearing `pden_vd3` (system PLL) or `pden_vd5` (USB PHYs) in PDRUNCFG0, wait for `vd_ok_load(2)` / `vd_ok_load(4)` before using the PLL or PHY. |
| `power::pwrswack` | After powering a memory bank back on (PDRUNCFG0 `pden_sram*`/`usb_ram`/`rom`), wait for its bit before touching it. |
| `iocon::pin(11/12)` (P0_11/12) | Reset to FUNC 6, SWCLK/SWDIO. Reconfiguring them cuts off the debugger (recover by holding ISP at reset). |
| `can::tscv`, `can::etscv` | Any write resets (`tscv`) or loads (`etscv`) the counter, whatever the value. |
| `flexcomm::pselid` | Select the function before touching FIFOCFG. `lock` is sticky until the Flexcomm is reset. |
| `usart::` | Only 32-bit writes are supported (UM10912 25.7.1); the PAC always writes words. |
| `usart::brg` | Change only while `cfg.enable` = 0, after the transmitter and receiver are idle. |
| `usart::ctl.txbrken` | Set `txdis` and wait for `stat.txdisstat` first, or the character being sent is corrupted. |
| `spi::cfg` | Setup order (UM10912 26.6.1): disable the FIFOs, write CFG with `enable` = 0, enable the FIFOs, then `enable`. Change CFG only while disabled and idle. |
| `spi::fifowr` | A word write with a non-zero upper half replaces **all** control bits (SSEL, eot, eof, rxignore, len); a zero upper half (or a byte/halfword write) keeps the previous ones. `rxignore` = false means every received word must be read, or the master stalls on a full RX FIFO. A receive-only slave still needs one write to load the control bits. |
| `i2c::mstctl`, `i2c::slvctl` | Write only while `stat.mstpending` / `stat.slvpending` is set (or to clear `mstdma`/`slvdma` after DMA). Set `mstdma`/`slvdma` together with or after `mstcontinue`/`slvcontinue`. |
| `i2c::timeout` | Changing it with time-outs enabled can trigger a false time-out: clear `cfg.timeouten`, write, set it again. |
| `i2c::slvctl.autoack` | Erratum I2C.1: unreliable when the CPU clock is 3× the I2C peripheral clock (the Flexcomm FCLK) or more. Keep FCLK equal to or half the CPU clock, or don't use autoack. |
| `usart::` RX timeout, `rxidle` interrupt | Errata USART.1/USART.2: not supported on this silicon. |
| `wwdt::feed` | 0xAA then 0x55 with **no other WWDT access in between** (an interrupt handler or a debugger view touching WWDT registers counts): otherwise an immediate watchdog event. Feed in a critical section. Setting `wden` alone doesn't start the watchdog: the first feed does. Feeding while TV > `window`, or writing TC early with `wdprotect`, is also a watchdog event. |
| `wwdt::tv` | Lags the counter by up to 6 WDCLK + 6 APB clocks. |
| EEPROM programming | Write 1..32 words of one page at `0x4010_8000 + 128 * page`, then `cmd` = `EraseProgram` (or use `autoprog`). The page programmed is the one of the **last AHB transfer**: no EEPROM reads between the page writes and the command. Each word may be written once per page cycle; written data can't be read back until programmed. While programming (< 3 ms) any AHB access to the EEPROM and any APB write to the controller returns a **bus error** (HardFault): wait for `intstat.prog_done` (polling `intstat` is fine: only APB *writes* fault), or enable `intenset.prog_done` and IRQ 52 (`EEPROM`). The last page (trim data) isn't writable. This crate's firmware only reads the EEPROM. |
| `eeprom::pwrdwn` | Never set during an operation; after clearing it, wait 100 µs. |
| `eeprom::clkdiv` | EEPROM clock must be 0.8 to 1.6 MHz: recompute when the system clock changes. |
| `ctimer::tcr.crst` | Holds TC and PC at 0 until written back to 0: a reset is two writes. It also reloads `mr(n)` from `msr(n)` where `mcr.mrrl(n)` is set. |
| `ctimer::mr(n)` (time driver) | A match fires only when TC *equals* `mr(n)`: an alarm written after TC has passed it fires one wrap (2^32 ticks) later. Write `mr(n)`, then re-read `tc` and handle the alarm yourself if it is already due. TC wraps silently: catch the wrap (or half-wraps) with another match channel. |
| CTIMER clocks and resets | CTIMER0/1/2 are in AHBCLKCTRL1/PRESETCTRL1 (bits 26, 27, 22); CTIMER3/4 in ASYNCAPBCLKCTRL/ASYNCPRESETCTRL (bits 13, 14), behind the async APB bridge. UM10912 17.3 gets the reset registers wrong (it puts CTIMER0/1 in ASYNCPRESETCTRL); the SDK has them as above. |
| `ctimer::` DMA | An MR0/MR1 DMA request may already be pending before the first match: clear it by writing 1 to `ir.mrint(n)` before enabling the DMA channel. |
| `usbhsd::devcmdstat.setup`, `usb0::devcmdstat.setup` | Clear it only after clearing Active and Stall of EP0 OUT and EP0 IN in the endpoint list (UM10912 fig. 174); while it is set, all IN and OUT tokens are NAKed. |
| `usbhsd::devcmdstat.dev_addr`, `usb0::devcmdstat.dev_addr` | For SET_ADDRESS, write it before completing the status stage. |
| USB1 endpoint list (RAM) | Not registers, HAL only: don't change a word while its Active bit is set (use `epskip`); EP0's Active isn't cleared by the hardware; after a bus reset set the Disabled bit of every endpoint. |
| USB1 endpoint list (RAM) | lpc55-hal saw an IN endpoint's `ep_int` set while its Active bit was still 1 ("WHYY is this sometimes still active?"): check Active before treating an IN interrupt as completion. |
| `pint::pmsrc`, `pint::pmcfg` | Any write (a `modify()` of a single slice included) erases the sticky edge history of **all** slices; so does clearing both `pmctrl.sel_pmatch` and `ena_rxev`. Configure both before setting `pmctrl`, or spurious interrupts can fire. |
| PINT, GINT inputs | Only ports 0 and 1 (`pintsel.intpin` 0..63, `gint::port_pol/port_ena(0..1)`); on LQFP100 that is every pin. The input bypasses the IOCON function select, but a pin in analog mode (`digimode` = false) reads as 0: set `digimode`. Wake-up from deep-sleep also needs the STARTER bit; pattern match can't wake the chip. |
| `inputmux::pintsel(n)`, `inputmux::freqmeas_*` | Narrower than UM10912 says (board write test): PINTSEL.INTPIN is 7 bits, reset `0x7F` = no pin (UM: 8 bits, reset 0); FREQMEAS CLKIN is 4 bits, reset `0xF` = no clock (UM: 5 bits, `0x1F`). Code that writes UM's `0x1F` to deselect gets `0xF`, which is still "none". The PAC has the measured widths. |
| DMA abort | `enableclr`, wait until `busy.bsy(n)` is 0, then `abort`; enable again afterwards (the SDK's `DMA_AbortTransfer`). Disabling alone only pauses the channel. |
| DMA descriptors (RAM) | Table at `srambase`, 512-byte aligned, 16 bytes per channel; linked descriptors 16-byte aligned. The controller modifies the channel's entry in the table: rewrite it before every new transfer (linked descriptors elsewhere are left alone). Addresses are **end** addresses: start + `xfercount` × increment. |
| `dma::channel(n).xfercfg.xfercount` | `0x3FF` means both "done" and "1024 left"; inside an active chain they can't be told apart (SDK: use at most 1023 transfers per descriptor if the remaining count matters). (`xfercount` + 1) must be a multiple of the burst size 2^`burstpower`. |
| `dma::channel(n).cfg` | Level triggering with `trigburst` = false: hardware triggers only, no `swtrig`/`settrig`. `ctrl.enable` = false clears asserted triggers but doesn't prevent re-triggering after re-enabling. |
| `sct::count`, `sct::state`, `sct::match_(i)`, `sct::output` | Writing while the counter (for `output`: any counter) isn't halted is a **bus error** (HardFault), not an ignored write. A word write to an L/H pair can half succeed (`conflag.buserrl/h`). To change a PWM duty cycle while running, write `matchrel(i)` (loaded at the next cycle start, unless `config.noreload_l/h`). |
| `sct::config`, `sct::dmareq(i)` | Word writes only; a halfword write is a bus error (the PAC always writes words). Write CONFIG before any other SCT register. |
| `sct::ctrl.pre_l/h` | Clear the counter (`clrctr`) whenever the prescaler changes. With `config.clkmode` = Asynchronous, wait 12 system clocks between two CTRL writes. |
| `sct::ev(n).ctrl` | Only the highest-numbered event of a counter changes its state in a given clock; the other actions of simultaneous events all happen. In dual-counter mode, events change outputs only while **neither** counter is halted. |
| SCT clock | At most 100 MHz (UM10912 16.3); `config.insync(n)` may only be cleared for synchronous inputs at ≤ 100 MHz. |
| `rtc::ctrl.swreset` | Set at power-up. Clear it in a write of its own before any other RTC write (other bits in the same write are lost). A system reset doesn't reset the RTC. |
| `rtc::count` | Write only while `ctrl.rtc_en` = 0. Reads aren't synchronized to the 1 Hz tick: read until two reads agree. |
| `rtc::wake` | Don't write while counting; needs `ctrl.rtc1khz_en` (and `rtc_en`). |
| `rit::counter`, `rit::counter_h` | 48 bits in two registers, not latched together: read H, L, H and retry if H changed. Stop the counter (`ctrl.riten` = 0) before writing it. `riten` and `ritenbr` are 1 at reset: the counter runs as soon as the clock is on, and stops while the debugger halts the CPU. |
