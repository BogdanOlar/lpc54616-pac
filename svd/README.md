# SVD for the LPC54616

| File | Source |
|---|---|
| `LPC54616.xml` | NXP's [`mcux-soc-svd`](https://github.com/nxp-mcuxpresso/mcux-soc-svd), path `LPC54616/LPC54616.xml`, commit `bbcf98332c` (28 Jul 2022, "Apply MCUXpresso 2.12.0 release update"; the latest change to this file as of 2 Dec 2026). Downloaded 2 Dec 2026. |
| `LPC54616.yaml` | Our chiptool transforms, applied by `../update.sh`. |
| (POWER block, in `LPC54616.yaml`) | Not in the SVD or UM10912. Register layout (offsets, VDCTRL level encoding, MREG_VDOK bits 5/9, PWRSWACK bit mapping, LPCTRL deep-sleep value) taken from the NXP MCUXpresso SDK's `devices/LPC/LPC54000/LPC54628/drivers/fsl_power.c` (power driver 2.2.0), in Zephyr's [`hal_nxp`](https://github.com/zephyrproject-rtos/hal_nxp) module (`mcux/mcux-sdk-ng`, file last changed in commit `310503b54`, 14 Jul 2026; SHA-256 `0b5d5b6539b8fb96bd4dac0cd7ef7a5f0f86497770e918e33e50652392127820`). Copyright 2016 Freescale Semiconductor, Inc.; 2016, 2021, 2024 NXP. Licence: BSD-3-Clause. Only the register map is used (no code); descriptions are ours, plus values read on the board. |

- **SHA-256:** `875130684e596a5cbd25dee2498f988994f5a8e1ac2c0902e04e97d3f0f951c6`
- **Licence:** BSD-3-Clause (copyright 2016–2022 NXP, stated in the file's `<licenseText>`), so it's fine to
  ship in this (public) repo.
- **Covers:** LPC54616J256ET180, J512BD100 (ours), J512BD208, J512ET100.

`LPC54616.xml` is never edited: every fix goes into `LPC54616.yaml`.
