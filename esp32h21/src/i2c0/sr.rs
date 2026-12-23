#[doc = "Register `SR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Represents the cause of SCL clocking stretching in Slave mode.\\\\ 0: Stretching SCL low when the master starts to read data.\\\\ 1: Stretching SCL low when I2C TX FIFO is empty in Slave mode.\\\\ 2: Stretching SCL low when I2C RX FIFO is full in Slave mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum STRETCH_CAUSE {
    #[doc = "0: Stretching SCL low at the beginning of I2C read data state (address match)."]
    AddressMatch = 0,
    #[doc = "1: Stretching SCL low when I2C TX FIFO is empty in slave mode."]
    TxEmpty      = 1,
    #[doc = "2: Stretching SCL low when I2C RX FIFO is full in slave mode."]
    RxFull       = 2,
    #[doc = "3: Stretching SCL low while sending ACK (reset default)."]
    SendingAck   = 3,
}
impl From<STRETCH_CAUSE> for u8 {
    #[inline(always)]
    fn from(variant: STRETCH_CAUSE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for STRETCH_CAUSE {
    type Ux = u8;
}
impl crate::IsEnum for STRETCH_CAUSE {}
impl crate::FieldReader<STRETCH_CAUSE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> STRETCH_CAUSE {
        match self.bits {
            0 => STRETCH_CAUSE::AddressMatch,
            1 => STRETCH_CAUSE::TxEmpty,
            2 => STRETCH_CAUSE::RxFull,
            3 => STRETCH_CAUSE::SendingAck,
            _ => unreachable!(),
        }
    }
    #[doc = "Stretching SCL low at the beginning of I2C read data state (address match)."]
    #[inline(always)]
    pub fn is_address_match(&self) -> bool {
        *self == STRETCH_CAUSE::AddressMatch
    }
    #[doc = "Stretching SCL low when I2C TX FIFO is empty in slave mode."]
    #[inline(always)]
    pub fn is_tx_empty(&self) -> bool {
        *self == STRETCH_CAUSE::TxEmpty
    }
    #[doc = "Stretching SCL low when I2C RX FIFO is full in slave mode."]
    #[inline(always)]
    pub fn is_rx_full(&self) -> bool {
        *self == STRETCH_CAUSE::RxFull
    }
    #[doc = "Stretching SCL low while sending ACK (reset default)."]
    #[inline(always)]
    pub fn is_sending_ack(&self) -> bool {
        *self == STRETCH_CAUSE::SendingAck
    }
}
#[doc = "Represents the states of the I2C module state machine.\\\\ 0: Idle\\\\ 1: Address shift\\\\ 2: ACK address\\\\ 3: Rx data\\\\ 4: Tx data\\\\ 5: Send ACK\\\\ 6: Wait ACK \\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCL_MAIN_STATE_LAST {
    #[doc = "0: Idle."]
    Idle         = 0,
    #[doc = "1: Address shift."]
    AddressShift = 1,
    #[doc = "2: ACK address."]
    AckAddress   = 2,
    #[doc = "3: RX data."]
    RxData       = 3,
    #[doc = "4: TX data."]
    TxData       = 4,
    #[doc = "5: Send ACK."]
    SendAck      = 5,
    #[doc = "6: Wait ACK."]
    WaitAck      = 6,
}
impl From<SCL_MAIN_STATE_LAST> for u8 {
    #[inline(always)]
    fn from(variant: SCL_MAIN_STATE_LAST) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCL_MAIN_STATE_LAST {
    type Ux = u8;
}
impl crate::IsEnum for SCL_MAIN_STATE_LAST {}
impl crate::FieldReader<SCL_MAIN_STATE_LAST> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SCL_MAIN_STATE_LAST> {
        match self.bits {
            0 => Some(SCL_MAIN_STATE_LAST::Idle),
            1 => Some(SCL_MAIN_STATE_LAST::AddressShift),
            2 => Some(SCL_MAIN_STATE_LAST::AckAddress),
            3 => Some(SCL_MAIN_STATE_LAST::RxData),
            4 => Some(SCL_MAIN_STATE_LAST::TxData),
            5 => Some(SCL_MAIN_STATE_LAST::SendAck),
            6 => Some(SCL_MAIN_STATE_LAST::WaitAck),
            _ => None,
        }
    }
    #[doc = "Idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::Idle
    }
    #[doc = "Address shift."]
    #[inline(always)]
    pub fn is_address_shift(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::AddressShift
    }
    #[doc = "ACK address."]
    #[inline(always)]
    pub fn is_ack_address(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::AckAddress
    }
    #[doc = "RX data."]
    #[inline(always)]
    pub fn is_rx_data(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::RxData
    }
    #[doc = "TX data."]
    #[inline(always)]
    pub fn is_tx_data(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::TxData
    }
    #[doc = "Send ACK."]
    #[inline(always)]
    pub fn is_send_ack(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::SendAck
    }
    #[doc = "Wait ACK."]
    #[inline(always)]
    pub fn is_wait_ack(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::WaitAck
    }
}
#[doc = "Represents the states of the state machine used to produce SCL.\\\\ 0: Idle\\\\ 1: Start\\\\ 2: Negative edge\\\\ 3: Low\\\\ 4: Positive edge\\\\ 5: High\\\\ 6: Stop \\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCL_STATE_LAST {
    #[doc = "0: Idle."]
    Idle         = 0,
    #[doc = "1: Start."]
    Start        = 1,
    #[doc = "2: Negative edge."]
    NegativeEdge = 2,
    #[doc = "3: Low."]
    Low          = 3,
    #[doc = "4: Positive edge."]
    PositiveEdge = 4,
    #[doc = "5: High."]
    High         = 5,
    #[doc = "6: Stop."]
    Stop         = 6,
}
impl From<SCL_STATE_LAST> for u8 {
    #[inline(always)]
    fn from(variant: SCL_STATE_LAST) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCL_STATE_LAST {
    type Ux = u8;
}
impl crate::IsEnum for SCL_STATE_LAST {}
impl crate::FieldReader<SCL_STATE_LAST> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SCL_STATE_LAST> {
        match self.bits {
            0 => Some(SCL_STATE_LAST::Idle),
            1 => Some(SCL_STATE_LAST::Start),
            2 => Some(SCL_STATE_LAST::NegativeEdge),
            3 => Some(SCL_STATE_LAST::Low),
            4 => Some(SCL_STATE_LAST::PositiveEdge),
            5 => Some(SCL_STATE_LAST::High),
            6 => Some(SCL_STATE_LAST::Stop),
            _ => None,
        }
    }
    #[doc = "Idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == SCL_STATE_LAST::Idle
    }
    #[doc = "Start."]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == SCL_STATE_LAST::Start
    }
    #[doc = "Negative edge."]
    #[inline(always)]
    pub fn is_negative_edge(&self) -> bool {
        *self == SCL_STATE_LAST::NegativeEdge
    }
    #[doc = "Low."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == SCL_STATE_LAST::Low
    }
    #[doc = "Positive edge."]
    #[inline(always)]
    pub fn is_positive_edge(&self) -> bool {
        *self == SCL_STATE_LAST::PositiveEdge
    }
    #[doc = "High."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == SCL_STATE_LAST::High
    }
    #[doc = "Stop."]
    #[inline(always)]
    pub fn is_stop(&self) -> bool {
        *self == SCL_STATE_LAST::Stop
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represents the received ACK value in Master mode or Slave mode.\\\\ 0: ACK\\\\ 1: NACK\\\\"]
    #[inline(always)]
    pub fn resp_rec(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents the transfer direction in Slave mode.\\\\ 0: Master writes to slave\\\\ 1: Master reads from slave\\\\"]
    #[inline(always)]
    pub fn slave_rw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents whether the I2C controller loses control of SCL line.\\\\ 0: No arbitration lost\\\\ 1: Arbitration lost\\\\"]
    #[inline(always)]
    pub fn arb_lost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents the I2C bus state.\\\\ 0: The I2C bus is in idle state\\\\ 1: The I2C bus is busy transferring data\\\\"]
    #[inline(always)]
    pub fn bus_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents whether the address sent by the master is equal to the address of the slave.\\\\ Valid only when the module is configured as an I2C Slave.\\\\ 0: Not equal\\\\ 1: Equal\\\\"]
    #[inline(always)]
    pub fn slave_addressed(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 8:13 - Represents the number of data bytes received in RAM."]
    #[inline(always)]
    pub fn rxfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - Represents the cause of SCL clocking stretching in Slave mode.\\\\ 0: Stretching SCL low when the master starts to read data.\\\\ 1: Stretching SCL low when I2C TX FIFO is empty in Slave mode.\\\\ 2: Stretching SCL low when I2C RX FIFO is full in Slave mode."]
    #[inline(always)]
    pub fn stretch_cause(&self) -> crate::FieldReader<STRETCH_CAUSE> {
        <crate::FieldReader<STRETCH_CAUSE>>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 18:23 - Represents the number of data bytes to be sent."]
    #[inline(always)]
    pub fn txfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
    #[doc = "Bits 24:26 - Represents the states of the I2C module state machine.\\\\ 0: Idle\\\\ 1: Address shift\\\\ 2: ACK address\\\\ 3: Rx data\\\\ 4: Tx data\\\\ 5: Send ACK\\\\ 6: Wait ACK \\\\"]
    #[inline(always)]
    pub fn scl_main_state_last(&self) -> crate::FieldReader<SCL_MAIN_STATE_LAST> {
        <crate::FieldReader<SCL_MAIN_STATE_LAST>>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Represents the states of the state machine used to produce SCL.\\\\ 0: Idle\\\\ 1: Start\\\\ 2: Negative edge\\\\ 3: Low\\\\ 4: Positive edge\\\\ 5: High\\\\ 6: Stop \\\\"]
    #[inline(always)]
    pub fn scl_state_last(&self) -> crate::FieldReader<SCL_STATE_LAST> {
        <crate::FieldReader<SCL_STATE_LAST>>::new(((self.bits >> 28) & 7) as u8)
    }
}
#[doc = "`SR` register"]
pub struct SR_SPEC;
unsafe impl crate::RegisterSpec for SR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
