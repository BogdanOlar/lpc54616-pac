#[doc = "Node activity."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Activity {
    #[doc = "Node is synchronizing on CAN communication."]
    Synchronizing = 0x0,
    #[doc = "Node is neither receiver nor transmitter."]
    Idle = 0x01,
    #[doc = "Node is operating as receiver."]
    Receiver = 0x02,
    #[doc = "Node is operating as transmitter."]
    Transmitter = 0x03,
}
impl Activity {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Activity {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Activity {
    #[inline(always)]
    fn from(val: u8) -> Activity {
        Activity::from_bits(val)
    }
}
impl From<Activity> for u8 {
    #[inline(always)]
    fn from(val: Activity) -> u8 {
        Activity::to_bits(val)
    }
}
#[doc = "Data field size of a Rx or Tx buffer element."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DataFieldSize {
    #[doc = "8 byte data field."]
    Bytes8 = 0x0,
    #[doc = "12 byte data field."]
    Bytes12 = 0x01,
    #[doc = "16 byte data field."]
    Bytes16 = 0x02,
    #[doc = "20 byte data field."]
    Bytes20 = 0x03,
    #[doc = "24 byte data field."]
    Bytes24 = 0x04,
    #[doc = "32 byte data field."]
    Bytes32 = 0x05,
    #[doc = "48 byte data field."]
    Bytes48 = 0x06,
    #[doc = "64 byte data field."]
    Bytes64 = 0x07,
}
impl DataFieldSize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> DataFieldSize {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for DataFieldSize {
    #[inline(always)]
    fn from(val: u8) -> DataFieldSize {
        DataFieldSize::from_bits(val)
    }
}
impl From<DataFieldSize> for u8 {
    #[inline(always)]
    fn from(val: DataFieldSize) -> u8 {
        DataFieldSize::to_bits(val)
    }
}
#[doc = "Debug message status."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DebugMessageStatus {
    #[doc = "Idle state, wait for reception of debug messages, DMA request is cleared."]
    Idle = 0x0,
    #[doc = "Debug message A received."]
    A = 0x01,
    #[doc = "Debug messages A, B received."]
    Ab = 0x02,
    #[doc = "Debug messages A, B, C received, DMA request is set."]
    Abc = 0x03,
}
impl DebugMessageStatus {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> DebugMessageStatus {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for DebugMessageStatus {
    #[inline(always)]
    fn from(val: u8) -> DebugMessageStatus {
        DebugMessageStatus::from_bits(val)
    }
}
impl From<DebugMessageStatus> for u8 {
    #[inline(always)]
    fn from(val: DebugMessageStatus) -> u8 {
        DebugMessageStatus::to_bits(val)
    }
}
#[doc = "Last error code."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lec {
    #[doc = "No error since the last successful transfer."]
    NoError = 0x0,
    #[doc = "More than 5 equal bits in a sequence."]
    Stuff = 0x01,
    #[doc = "A fixed-format part of a frame has the wrong format."]
    Form = 0x02,
    #[doc = "Transmitted message was not acknowledged."]
    Ack = 0x03,
    #[doc = "Sent recessive but monitored dominant."]
    Bit1 = 0x04,
    #[doc = "Sent dominant but monitored recessive."]
    Bit0 = 0x05,
    #[doc = "CRC check sum of a received message was incorrect."]
    Crc = 0x06,
    #[doc = "No CAN bus event since the last CPU read."]
    NoChange = 0x07,
}
impl Lec {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lec {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lec {
    #[inline(always)]
    fn from(val: u8) -> Lec {
        Lec::from_bits(val)
    }
}
impl From<Lec> for u8 {
    #[inline(always)]
    fn from(val: Lec) -> u8 {
        Lec::to_bits(val)
    }
}
#[doc = "Message storage indicator."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MessageStorageIndicator {
    #[doc = "No FIFO selected."]
    NoFifo = 0x0,
    #[doc = "FIFO message lost."]
    Lost = 0x01,
    #[doc = "Message stored in FIFO 0."]
    Fifo0 = 0x02,
    #[doc = "Message stored in FIFO 1."]
    Fifo1 = 0x03,
}
impl MessageStorageIndicator {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> MessageStorageIndicator {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for MessageStorageIndicator {
    #[inline(always)]
    fn from(val: u8) -> MessageStorageIndicator {
        MessageStorageIndicator::from_bits(val)
    }
}
impl From<MessageStorageIndicator> for u8 {
    #[inline(always)]
    fn from(val: MessageStorageIndicator) -> u8 {
        MessageStorageIndicator::to_bits(val)
    }
}
#[doc = "Treatment of frames that match no filter element."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum NonMatchingFrames {
    #[doc = "Accept in Rx FIFO 0."]
    AcceptFifo0 = 0x0,
    #[doc = "Accept in Rx FIFO 1."]
    AcceptFifo1 = 0x01,
    #[doc = "Reject (3 also rejects)."]
    Reject = 0x02,
    _RESERVED_3 = 0x03,
}
impl NonMatchingFrames {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> NonMatchingFrames {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for NonMatchingFrames {
    #[inline(always)]
    fn from(val: u8) -> NonMatchingFrames {
        NonMatchingFrames::from_bits(val)
    }
}
impl From<NonMatchingFrames> for u8 {
    #[inline(always)]
    fn from(val: NonMatchingFrames) -> u8 {
        NonMatchingFrames::to_bits(val)
    }
}
#[doc = "Timeout select."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TimeoutSelect {
    #[doc = "Continuous operation."]
    Continuous = 0x0,
    #[doc = "Timeout controlled by the Tx event FIFO."]
    TxEventFifo = 0x01,
    #[doc = "Timeout controlled by Rx FIFO 0."]
    RxFifo0 = 0x02,
    #[doc = "Timeout controlled by Rx FIFO 1."]
    RxFifo1 = 0x03,
}
impl TimeoutSelect {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TimeoutSelect {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TimeoutSelect {
    #[inline(always)]
    fn from(val: u8) -> TimeoutSelect {
        TimeoutSelect::from_bits(val)
    }
}
impl From<TimeoutSelect> for u8 {
    #[inline(always)]
    fn from(val: TimeoutSelect) -> u8 {
        TimeoutSelect::to_bits(val)
    }
}
#[doc = "Timestamp select."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TimestampSelect {
    #[doc = "Timestamp counter value static at 0 (3 does the same)."]
    Zero = 0x0,
    #[doc = "Timestamp counter incremented according to TCP."]
    Increment = 0x01,
    #[doc = "External timestamp counter value used."]
    External = 0x02,
    _RESERVED_3 = 0x03,
}
impl TimestampSelect {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TimestampSelect {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TimestampSelect {
    #[inline(always)]
    fn from(val: u8) -> TimestampSelect {
        TimestampSelect::from_bits(val)
    }
}
impl From<TimestampSelect> for u8 {
    #[inline(always)]
    fn from(val: TimestampSelect) -> u8 {
        TimestampSelect::to_bits(val)
    }
}
#[doc = "Control of the CAN_TXD pin."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TxPinControl {
    #[doc = "CAN_TXD controlled by the CAN core (reset value)."]
    Core = 0x0,
    #[doc = "Sample point can be monitored at CAN_TXD."]
    SamplePoint = 0x01,
    #[doc = "Dominant level at CAN_TXD."]
    Dominant = 0x02,
    #[doc = "Recessive level at CAN_TXD."]
    Recessive = 0x03,
}
impl TxPinControl {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TxPinControl {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TxPinControl {
    #[inline(always)]
    fn from(val: u8) -> TxPinControl {
        TxPinControl::from_bits(val)
    }
}
impl From<TxPinControl> for u8 {
    #[inline(always)]
    fn from(val: TxPinControl) -> u8 {
        TxPinControl::to_bits(val)
    }
}
