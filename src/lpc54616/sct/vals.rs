#[doc = "Count direction."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bidir {
    #[doc = "Count up to the limit, then clear to 0."]
    Up = 0x0,
    #[doc = "Count up to the limit, then down to a limit or 0."]
    UpDown = 0x01,
}
impl Bidir {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bidir {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bidir {
    #[inline(always)]
    fn from(val: u8) -> Bidir {
        Bidir::from_bits(val)
    }
}
impl From<Bidir> for u8 {
    #[inline(always)]
    fn from(val: Bidir) -> u8 {
        Bidir::to_bits(val)
    }
}
#[doc = "Clock input and edge."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cksel {
    #[doc = "Rising edges on input 0."]
    Input0Rise = 0x0,
    #[doc = "Falling edges on input 0."]
    Input0Fall = 0x01,
    #[doc = "Rising edges on input 1."]
    Input1Rise = 0x02,
    #[doc = "Falling edges on input 1."]
    Input1Fall = 0x03,
    #[doc = "Rising edges on input 2."]
    Input2Rise = 0x04,
    #[doc = "Falling edges on input 2."]
    Input2Fall = 0x05,
    #[doc = "Rising edges on input 3."]
    Input3Rise = 0x06,
    #[doc = "Falling edges on input 3."]
    Input3Fall = 0x07,
    #[doc = "Rising edges on input 4."]
    Input4Rise = 0x08,
    #[doc = "Falling edges on input 4."]
    Input4Fall = 0x09,
    #[doc = "Rising edges on input 5."]
    Input5Rise = 0x0a,
    #[doc = "Falling edges on input 5."]
    Input5Fall = 0x0b,
    #[doc = "Rising edges on input 6."]
    Input6Rise = 0x0c,
    #[doc = "Falling edges on input 6."]
    Input6Fall = 0x0d,
    #[doc = "Rising edges on input 7."]
    Input7Rise = 0x0e,
    #[doc = "Falling edges on input 7."]
    Input7Fall = 0x0f,
}
impl Cksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cksel {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cksel {
    #[inline(always)]
    fn from(val: u8) -> Cksel {
        Cksel::from_bits(val)
    }
}
impl From<Cksel> for u8 {
    #[inline(always)]
    fn from(val: Cksel) -> u8 {
        Cksel::to_bits(val)
    }
}
#[doc = "SCT clock mode."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clkmode {
    #[doc = "The SCT clock (SYSCON SCTCLKSEL/SCTCLKDIV, at most 100 MHz) clocks everything."]
    System = 0x0,
    #[doc = "The SCT clock clocks the module, but counters and prescalers count only on the cksel edge."]
    SampledSystem = 0x01,
    #[doc = "The cksel input, synchronized to the SCT clock, clocks the module; both phases must be longer than one SCT clock."]
    Input = 0x02,
    #[doc = "The cksel input clocks the module directly (at least half the system clock rate)."]
    Asynchronous = 0x03,
}
impl Clkmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clkmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clkmode {
    #[inline(always)]
    fn from(val: u8) -> Clkmode {
        Clkmode::from_bits(val)
    }
}
impl From<Clkmode> for u8 {
    #[inline(always)]
    fn from(val: Clkmode) -> u8 {
        Clkmode::to_bits(val)
    }
}
#[doc = "Event condition."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Combmode {
    #[doc = "The match or the I/O condition."]
    Or = 0x0,
    #[doc = "The match only."]
    Match = 0x01,
    #[doc = "The I/O condition only."]
    Io = 0x02,
    #[doc = "The match and the I/O condition in the same clock."]
    And = 0x03,
}
impl Combmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Combmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Combmode {
    #[inline(always)]
    fn from(val: u8) -> Combmode {
        Combmode::from_bits(val)
    }
}
impl From<Combmode> for u8 {
    #[inline(always)]
    fn from(val: Combmode) -> u8 {
        Combmode::to_bits(val)
    }
}
#[doc = "Effect of a simultaneous set and clear."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Conflict {
    #[doc = "No change (a no-change conflict: conflag.ncflag(n))."]
    NoChange = 0x0,
    #[doc = "Set the output (or clear it, per outputdirctrl.setclr(n))."]
    Set = 0x01,
    #[doc = "Clear the output (or set it, per outputdirctrl.setclr(n))."]
    Clear = 0x02,
    #[doc = "Toggle the output."]
    Toggle = 0x03,
}
impl Conflict {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Conflict {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Conflict {
    #[inline(always)]
    fn from(val: u8) -> Conflict {
        Conflict::from_bits(val)
    }
}
impl From<Conflict> for u8 {
    #[inline(always)]
    fn from(val: Conflict) -> u8 {
        Conflict::to_bits(val)
    }
}
#[doc = "Count direction qualifier. 3 is reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Direction {
    #[doc = "Any direction."]
    Independent = 0x0,
    #[doc = "Only while counting up."]
    Up = 0x01,
    #[doc = "Only while counting down."]
    Down = 0x02,
    _RESERVED_3 = 0x03,
}
impl Direction {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Direction {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Direction {
    #[inline(always)]
    fn from(val: u8) -> Direction {
        Direction::from_bits(val)
    }
}
impl From<Direction> for u8 {
    #[inline(always)]
    fn from(val: Direction) -> u8 {
        Direction::to_bits(val)
    }
}
#[doc = "Counter of an event."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Hevent {
    #[doc = "L (or unified) counter: its state and the L match register."]
    LCounter = 0x0,
    #[doc = "H counter: its state and the H match register. Not with unify."]
    HCounter = 0x01,
}
impl Hevent {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Hevent {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Hevent {
    #[inline(always)]
    fn from(val: u8) -> Hevent {
        Hevent::from_bits(val)
    }
}
impl From<Hevent> for u8 {
    #[inline(always)]
    fn from(val: Hevent) -> u8 {
        Hevent::to_bits(val)
    }
}
#[doc = "I/O condition."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Iocond {
    #[doc = "Low level."]
    Low = 0x0,
    #[doc = "Rising edge."]
    Rise = 0x01,
    #[doc = "Falling edge."]
    Fall = 0x02,
    #[doc = "High level."]
    High = 0x03,
}
impl Iocond {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Iocond {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Iocond {
    #[inline(always)]
    fn from(val: u8) -> Iocond {
        Iocond::from_bits(val)
    }
}
impl From<Iocond> for u8 {
    #[inline(always)]
    fn from(val: Iocond) -> u8 {
        Iocond::to_bits(val)
    }
}
#[doc = "I/O selection."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Outsel {
    #[doc = "iosel is an input."]
    Input = 0x0,
    #[doc = "iosel is an output."]
    Output = 0x01,
}
impl Outsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Outsel {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Outsel {
    #[inline(always)]
    fn from(val: u8) -> Outsel {
        Outsel::from_bits(val)
    }
}
impl From<Outsel> for u8 {
    #[inline(always)]
    fn from(val: Outsel) -> u8 {
        Outsel::to_bits(val)
    }
}
#[doc = "Match/capture register mode."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Regmod {
    #[doc = "Match: match_(i) and matchrel(i)."]
    Match = 0x0,
    #[doc = "Capture: cap(i) and capctrl(i)."]
    Capture = 0x01,
}
impl Regmod {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Regmod {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Regmod {
    #[inline(always)]
    fn from(val: u8) -> Regmod {
        Regmod::from_bits(val)
    }
}
impl From<Regmod> for u8 {
    #[inline(always)]
    fn from(val: Regmod) -> u8 {
        Regmod::to_bits(val)
    }
}
#[doc = "Set/clear behaviour of an output in bidirectional mode. 3 is reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Setclr {
    #[doc = "Set and clear don't depend on the count direction."]
    Independent = 0x0,
    #[doc = "Set and clear swap while the L (or unified) counter counts down."]
    LReversed = 0x01,
    #[doc = "Set and clear swap while the H counter counts down. Not with unify."]
    HReversed = 0x02,
    _RESERVED_3 = 0x03,
}
impl Setclr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Setclr {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Setclr {
    #[inline(always)]
    fn from(val: u8) -> Setclr {
        Setclr::from_bits(val)
    }
}
impl From<Setclr> for u8 {
    #[inline(always)]
    fn from(val: Setclr) -> u8 {
        Setclr::to_bits(val)
    }
}
#[doc = "State change."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Stateld {
    #[doc = "Add statev to the state (carry ignored)."]
    Add = 0x0,
    #[doc = "Load statev into the state."]
    Load = 0x01,
}
impl Stateld {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Stateld {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Stateld {
    #[inline(always)]
    fn from(val: u8) -> Stateld {
        Stateld::from_bits(val)
    }
}
impl From<Stateld> for u8 {
    #[inline(always)]
    fn from(val: Stateld) -> u8 {
        Stateld::to_bits(val)
    }
}
#[doc = "Counter configuration."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Unify {
    #[doc = "Two 16-bit counters, L and H."]
    DualCounter = 0x0,
    #[doc = "One 32-bit counter (the _L bits control it)."]
    UnifiedCounter = 0x01,
}
impl Unify {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Unify {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Unify {
    #[inline(always)]
    fn from(val: u8) -> Unify {
        Unify::from_bits(val)
    }
}
impl From<Unify> for u8 {
    #[inline(always)]
    fn from(val: Unify) -> u8 {
        Unify::to_bits(val)
    }
}
