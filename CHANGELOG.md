# Changelog

## [Unreleased]

## v0.1.0 - 2026-12-05

First release of `lpc54616-pac`, the peripheral access crate for the NXP LPC54616, generated with
[chiptool](https://github.com/embassy-rs/chiptool) from NXP's SVD plus a transform pipeline
(`svd/LPC54616.yaml`).

* Register blocks, fieldsets and enums for CAN0/1 (M_CAN 3.2.1), SYSCON, IOCON, GPIO, USBHSD, USB0, CTIMER, MRT,
  FLEXCOMM/USART/SPI/I2C/I2S, DMA, SCT, PINT, GINT, INPUTMUX, RTC, RIT, UTICK, CRC, ASYNC_SYSCON, OTPC, WWDT, FMC
  and EEPROM checked against UM10912 Rev 2.4 and the NXP SDK, with fixes the SVD lacks (missing registers and
  fields, wrong access types, wrong field widths found on the board).
* Merged duplicate blocks, fieldsets and enums; register and field arrays for per-pin, per-channel and
  per-endpoint registers (`iocon.pin(n)`, `gpio.b(n)`, `dma.enableset().ena(n)`, …).
* `**WARNING:**` doc paragraphs on registers with write-1-to-clear flags, read side effects, ignored writes and
  similar traps; the full list is in `footguns.md`.
* The undocumented POWER block (core voltage control) from the NXP SDK's `fsl_power.c`.
* Features: `rt` (default), `defmt`.
