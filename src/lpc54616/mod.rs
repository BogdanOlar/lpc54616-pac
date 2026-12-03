#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![doc = "Peripheral access API (generated using chiptool v0.1.0 (bcf538a 2026-05-18))"]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Interrupt {
    #[doc = "0 - WDT_BOD"]
    WDT_BOD = 0,
    #[doc = "1 - DMA0"]
    DMA0 = 1,
    #[doc = "2 - GINT0"]
    GINT0 = 2,
    #[doc = "3 - GINT1"]
    GINT1 = 3,
    #[doc = "4 - PIN_INT0"]
    PIN_INT0 = 4,
    #[doc = "5 - PIN_INT1"]
    PIN_INT1 = 5,
    #[doc = "6 - PIN_INT2"]
    PIN_INT2 = 6,
    #[doc = "7 - PIN_INT3"]
    PIN_INT3 = 7,
    #[doc = "8 - UTICK0"]
    UTICK0 = 8,
    #[doc = "9 - MRT0"]
    MRT0 = 9,
    #[doc = "10 - CTIMER0"]
    CTIMER0 = 10,
    #[doc = "11 - CTIMER1"]
    CTIMER1 = 11,
    #[doc = "12 - SCT0"]
    SCT0 = 12,
    #[doc = "13 - CTIMER3"]
    CTIMER3 = 13,
    #[doc = "14 - FLEXCOMM0"]
    FLEXCOMM0 = 14,
    #[doc = "15 - FLEXCOMM1"]
    FLEXCOMM1 = 15,
    #[doc = "16 - FLEXCOMM2"]
    FLEXCOMM2 = 16,
    #[doc = "17 - FLEXCOMM3"]
    FLEXCOMM3 = 17,
    #[doc = "18 - FLEXCOMM4"]
    FLEXCOMM4 = 18,
    #[doc = "19 - FLEXCOMM5"]
    FLEXCOMM5 = 19,
    #[doc = "20 - FLEXCOMM6"]
    FLEXCOMM6 = 20,
    #[doc = "21 - FLEXCOMM7"]
    FLEXCOMM7 = 21,
    #[doc = "22 - ADC0_SEQA"]
    ADC0_SEQA = 22,
    #[doc = "23 - ADC0_SEQB"]
    ADC0_SEQB = 23,
    #[doc = "24 - ADC0_THCMP"]
    ADC0_THCMP = 24,
    #[doc = "25 - DMIC0"]
    DMIC0 = 25,
    #[doc = "26 - HWVAD0"]
    HWVAD0 = 26,
    #[doc = "27 - USB0_NEEDCLK"]
    USB0_NEEDCLK = 27,
    #[doc = "28 - USB0"]
    USB0 = 28,
    #[doc = "29 - RTC"]
    RTC = 29,
    #[doc = "32 - PIN_INT4"]
    PIN_INT4 = 32,
    #[doc = "33 - PIN_INT5"]
    PIN_INT5 = 33,
    #[doc = "34 - PIN_INT6"]
    PIN_INT6 = 34,
    #[doc = "35 - PIN_INT7"]
    PIN_INT7 = 35,
    #[doc = "36 - CTIMER2"]
    CTIMER2 = 36,
    #[doc = "37 - CTIMER4"]
    CTIMER4 = 37,
    #[doc = "38 - RIT"]
    RIT = 38,
    #[doc = "39 - SPIFI0"]
    SPIFI0 = 39,
    #[doc = "40 - FLEXCOMM8"]
    FLEXCOMM8 = 40,
    #[doc = "41 - FLEXCOMM9"]
    FLEXCOMM9 = 41,
    #[doc = "42 - SDIO"]
    SDIO = 42,
    #[doc = "43 - CAN0_IRQ0"]
    CAN0_IRQ0 = 43,
    #[doc = "44 - CAN0_IRQ1"]
    CAN0_IRQ1 = 44,
    #[doc = "45 - CAN1_IRQ0"]
    CAN1_IRQ0 = 45,
    #[doc = "46 - CAN1_IRQ1"]
    CAN1_IRQ1 = 46,
    #[doc = "47 - USB1"]
    USB1 = 47,
    #[doc = "48 - USB1_NEEDCLK"]
    USB1_NEEDCLK = 48,
    #[doc = "49 - ETHERNET"]
    ETHERNET = 49,
    #[doc = "50 - ETHERNET_PMT"]
    ETHERNET_PMT = 50,
    #[doc = "51 - ETHERNET_MACLP"]
    ETHERNET_MACLP = 51,
    #[doc = "52 - EEPROM"]
    EEPROM = 52,
    #[doc = "55 - SMARTCARD0"]
    SMARTCARD0 = 55,
    #[doc = "56 - SMARTCARD1"]
    SMARTCARD1 = 56,
}
unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}
#[cfg(feature = "rt")]
mod _vectors;
#[doc = "LPC5460x System configuration (SYSCON)"]
pub const SYSCON: syscon::Syscon = unsafe { syscon::Syscon::from_ptr(0x4000_0000usize as _) };
#[doc = "LPC5411x I/O pin configuration (IOCON)"]
pub const IOCON: iocon::Iocon = unsafe { iocon::Iocon::from_ptr(0x4000_1000usize as _) };
#[doc = "LPC5411x Group GPIO input interrupt (GINT0/1)"]
pub const GINT0: gint::Gint = unsafe { gint::Gint::from_ptr(0x4000_2000usize as _) };
#[doc = "LPC5411x Group GPIO input interrupt (GINT0/1)"]
pub const GINT1: gint::Gint = unsafe { gint::Gint::from_ptr(0x4000_3000usize as _) };
#[doc = "LPC5411x Pin interrupt and pattern match (PINT)"]
pub const PINT: pint::Pint = unsafe { pint::Pint::from_ptr(0x4000_4000usize as _) };
#[doc = "LPC5411x Input multiplexing (INPUT MUX)"]
pub const INPUTMUX: inputmux::Inputmux =
    unsafe { inputmux::Inputmux::from_ptr(0x4000_5000usize as _) };
#[doc = "LPC5411x Standard counter/timers (CTIMER0 to 4)"]
pub const CTIMER0: ctimer::Ctimer = unsafe { ctimer::Ctimer::from_ptr(0x4000_8000usize as _) };
#[doc = "LPC5411x Standard counter/timers (CTIMER0 to 4)"]
pub const CTIMER1: ctimer::Ctimer = unsafe { ctimer::Ctimer::from_ptr(0x4000_9000usize as _) };
#[doc = "LPC5411x Windowed Watchdog Timer (WWDT)"]
pub const WWDT: wwdt::Wwdt = unsafe { wwdt::Wwdt::from_ptr(0x4000_c000usize as _) };
#[doc = "LPC5411x Multi-Rate Timer (MRT)"]
pub const MRT0: mrt::Mrt = unsafe { mrt::Mrt::from_ptr(0x4000_d000usize as _) };
#[doc = "LPC5411x Micro-tick Timer (UTICK)"]
pub const UTICK0: utick::Utick = unsafe { utick::Utick::from_ptr(0x4000_e000usize as _) };
#[doc = "LPC5460x EEPROM controller"]
pub const EEPROM: eeprom::Eeprom = unsafe { eeprom::Eeprom::from_ptr(0x4001_4000usize as _) };
#[doc = "This is the description of component otpc It is an eFUSE OTP (One Time Programmable memory) controller with APB bus interface. More details will follow."]
pub const OTPC: otpc::Otpc = unsafe { otpc::Otpc::from_ptr(0x4001_5000usize as _) };
#[doc = "Core voltage regulators (from the NXP SDK; not in UM10912)."]
pub const POWER: power::Power = unsafe { power::Power::from_ptr(0x4002_0000usize as _) };
#[doc = "LPC5411x Standard counter/timers (CTIMER0 to 4)"]
pub const CTIMER2: ctimer::Ctimer = unsafe { ctimer::Ctimer::from_ptr(0x4002_8000usize as _) };
#[doc = "LPC5411x Real-Time Clock (RTC)"]
pub const RTC: rtc::Rtc = unsafe { rtc::Rtc::from_ptr(0x4002_c000usize as _) };
#[doc = "LPC5460x Repetitive Interrupt Timer(RIT)"]
pub const RIT: rit::Rit = unsafe { rit::Rit::from_ptr(0x4002_d000usize as _) };
#[doc = "LPC5460x Flash signature generator"]
pub const FMC: fmc::Fmc = unsafe { fmc::Fmc::from_ptr(0x4003_4000usize as _) };
#[doc = "LPC5460x Smart Card Interface"]
pub const SMARTCARD0: smartcard::Smartcard =
    unsafe { smartcard::Smartcard::from_ptr(0x4003_6000usize as _) };
#[doc = "LPC5460x Smart Card Interface"]
pub const SMARTCARD1: smartcard::Smartcard =
    unsafe { smartcard::Smartcard::from_ptr(0x4003_7000usize as _) };
#[doc = "LPC5411x Asynchronous system configuration (ASYNC_SYSCON)"]
pub const ASYNC_SYSCON: async_syscon::AsyncSyscon =
    unsafe { async_syscon::AsyncSyscon::from_ptr(0x4004_0000usize as _) };
#[doc = "LPC5411x Standard counter/timers (CTIMER0 to 4)"]
pub const CTIMER3: ctimer::Ctimer = unsafe { ctimer::Ctimer::from_ptr(0x4004_8000usize as _) };
#[doc = "LPC5411x Standard counter/timers (CTIMER0 to 4)"]
pub const CTIMER4: ctimer::Ctimer = unsafe { ctimer::Ctimer::from_ptr(0x4004_9000usize as _) };
#[doc = "LPC5411x SPI Flash Interface (SPIFI)"]
pub const SPIFI0: spifi::Spifi = unsafe { spifi::Spifi::from_ptr(0x4008_0000usize as _) };
#[doc = "LPC5460x External Memory Controller (EMC)"]
pub const EMC: emc::Emc = unsafe { emc::Emc::from_ptr(0x4008_1000usize as _) };
#[doc = "LPC5411x DMA controller"]
pub const DMA0: dma::Dma = unsafe { dma::Dma::from_ptr(0x4008_2000usize as _) };
#[doc = "LPC5411x USB 2.0 Device Controller"]
pub const USB0: usb0::Usb0 = unsafe { usb0::Usb0::from_ptr(0x4008_4000usize as _) };
#[doc = "SCTimer/PWM (SCT)"]
pub const SCT0: sct::Sct = unsafe { sct::Sct::from_ptr(0x4008_5000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM0: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4008_6000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C0: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4008_6000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI0: spi::Spi = unsafe { spi::Spi::from_ptr(0x4008_6000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART0: usart::Usart = unsafe { usart::Usart::from_ptr(0x4008_6000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM1: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4008_7000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C1: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4008_7000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI1: spi::Spi = unsafe { spi::Spi::from_ptr(0x4008_7000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART1: usart::Usart = unsafe { usart::Usart::from_ptr(0x4008_7000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM2: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4008_8000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C2: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4008_8000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI2: spi::Spi = unsafe { spi::Spi::from_ptr(0x4008_8000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART2: usart::Usart = unsafe { usart::Usart::from_ptr(0x4008_8000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM3: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4008_9000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C3: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4008_9000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI3: spi::Spi = unsafe { spi::Spi::from_ptr(0x4008_9000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART3: usart::Usart = unsafe { usart::Usart::from_ptr(0x4008_9000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM4: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4008_a000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C4: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4008_a000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI4: spi::Spi = unsafe { spi::Spi::from_ptr(0x4008_a000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART4: usart::Usart = unsafe { usart::Usart::from_ptr(0x4008_a000usize as _) };
#[doc = "LPC5411x General Purpose I/O (GPIO)"]
pub const GPIO: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x4008_c000usize as _) };
#[doc = "LPC5411x DMIC Subsystem (DMIC))"]
pub const DMIC0: dmic::Dmic = unsafe { dmic::Dmic::from_ptr(0x4009_0000usize as _) };
#[doc = "LPC5460x Ethernet controller"]
pub const ENET: enet::Enet = unsafe { enet::Enet::from_ptr(0x4009_2000usize as _) };
#[doc = "LPC5460x USB1 High-speed Device Controller"]
pub const USBHSD: usbhsd::Usbhsd = unsafe { usbhsd::Usbhsd::from_ptr(0x4009_4000usize as _) };
#[doc = "LPC5411x CRC engine"]
pub const CRC_ENGINE: crc_engine::CrcEngine =
    unsafe { crc_engine::CrcEngine::from_ptr(0x4009_5000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM5: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4009_6000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C5: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4009_6000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI5: spi::Spi = unsafe { spi::Spi::from_ptr(0x4009_6000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART5: usart::Usart = unsafe { usart::Usart::from_ptr(0x4009_6000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM6: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4009_7000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C6: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4009_7000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI6: spi::Spi = unsafe { spi::Spi::from_ptr(0x4009_7000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART6: usart::Usart = unsafe { usart::Usart::from_ptr(0x4009_7000usize as _) };
#[doc = "LPC5411x I2S interface"]
pub const I2S0: i2s::I2s = unsafe { i2s::I2s::from_ptr(0x4009_7000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM7: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4009_8000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C7: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4009_8000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI7: spi::Spi = unsafe { spi::Spi::from_ptr(0x4009_8000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART7: usart::Usart = unsafe { usart::Usart::from_ptr(0x4009_8000usize as _) };
#[doc = "LPC5411x I2S interface"]
pub const I2S1: i2s::I2s = unsafe { i2s::I2s::from_ptr(0x4009_8000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM8: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4009_9000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C8: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4009_9000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI8: spi::Spi = unsafe { spi::Spi::from_ptr(0x4009_9000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART8: usart::Usart = unsafe { usart::Usart::from_ptr(0x4009_9000usize as _) };
#[doc = "LPC5411x Flexcomm serial communication"]
pub const FLEXCOMM9: flexcomm::Flexcomm =
    unsafe { flexcomm::Flexcomm::from_ptr(0x4009_a000usize as _) };
#[doc = "LPC5411x I2C-bus interfaces"]
pub const I2C9: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4009_a000usize as _) };
#[doc = "LPC5411x Serial Peripheral Interfaces (SPI)"]
pub const SPI9: spi::Spi = unsafe { spi::Spi::from_ptr(0x4009_a000usize as _) };
#[doc = "LPC5411x USARTs"]
pub const USART9: usart::Usart = unsafe { usart::Usart::from_ptr(0x4009_a000usize as _) };
#[doc = "SDMMC"]
pub const SDIF: sdif::Sdif = unsafe { sdif::Sdif::from_ptr(0x4009_b000usize as _) };
#[doc = "LPC5460x Controller Area Network Flexible Data"]
pub const CAN0: can::Can = unsafe { can::Can::from_ptr(0x4009_d000usize as _) };
#[doc = "LPC5460x Controller Area Network Flexible Data"]
pub const CAN1: can::Can = unsafe { can::Can::from_ptr(0x4009_e000usize as _) };
#[doc = "LPC5411x 12-bit ADC controller (ADC)"]
pub const ADC0: adc::Adc = unsafe { adc::Adc::from_ptr(0x400a_0000usize as _) };
#[doc = "LPC5460x USB0 Full-speed Host controller"]
pub const USBFSH: usbfsh::Usbfsh = unsafe { usbfsh::Usbfsh::from_ptr(0x400a_2000usize as _) };
#[doc = "LPC5460x USB1 High-speed Host Controller"]
pub const USBHSH: usbhsh::Usbhsh = unsafe { usbhsh::Usbhsh::from_ptr(0x400a_3000usize as _) };
#[doc = r" Number available in the NVIC for configuring priority"]
#[cfg(feature = "rt")]
pub const NVIC_PRIO_BITS: u8 = 3;
#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
#[cfg(feature = "rt")]
pub use Interrupt as interrupt;
pub mod adc;
pub mod async_syscon;
pub mod can;
pub mod crc_engine;
pub mod ctimer;
pub mod dma;
pub mod dmic;
pub mod eeprom;
pub mod emc;
pub mod enet;
pub mod flexcomm;
pub mod fmc;
pub mod gint;
pub mod gpio;
pub mod i2c;
pub mod i2s;
pub mod inputmux;
pub mod iocon;
pub mod mrt;
pub mod otpc;
pub mod pint;
pub mod power;
pub mod rit;
pub mod rtc;
pub mod sct;
pub mod sdif;
pub mod smartcard;
pub mod spi;
pub mod spifi;
pub mod syscon;
pub mod usart;
pub mod usb0;
pub mod usbfsh;
pub mod usbhsd;
pub mod usbhsh;
pub mod utick;
pub mod wwdt;
