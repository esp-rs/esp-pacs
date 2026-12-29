#[doc = "Register `SR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "This register stores the value of state machine for i2c module. 3'h0: SCL_MAIN_IDLE 3'h1: SCL_ADDRESS_SHIFT 3'h2: SCL_ACK_ADDRESS 3'h3: SCL_RX_DATA 3'h4 SCL_TX_DATA 3'h5:SCL_SEND_ACK 3'h6:SCL_WAIT_ACK\n\nValue on reset: 0"]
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
    #[doc = "3: Receive data."]
    RxData       = 3,
    #[doc = "4: Transmit data."]
    TxData       = 4,
    #[doc = "5: Send ACK."]
    SendAck      = 5,
    #[doc = "6: Wait for ACK."]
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
    #[doc = "Receive data."]
    #[inline(always)]
    pub fn is_rx_data(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::RxData
    }
    #[doc = "Transmit data."]
    #[inline(always)]
    pub fn is_tx_data(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::TxData
    }
    #[doc = "Send ACK."]
    #[inline(always)]
    pub fn is_send_ack(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::SendAck
    }
    #[doc = "Wait for ACK."]
    #[inline(always)]
    pub fn is_wait_ack(&self) -> bool {
        *self == SCL_MAIN_STATE_LAST::WaitAck
    }
}
#[doc = "This register stores the value of state machine to produce SCL. 3'h0: SCL_IDLE 3'h1:SCL_START 3'h2:SCL_LOW_EDGE 3'h3: SCL_LOW 3'h4:SCL_HIGH_EDGE 3'h5:SCL_HIGH 3'h6:SCL_STOP\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCL_STATE_LAST {
    #[doc = "0: Idle."]
    Idle    = 0,
    #[doc = "1: Start condition."]
    Start   = 1,
    #[doc = "2: Negative edge."]
    NegEdge = 2,
    #[doc = "3: Low level."]
    Low     = 3,
    #[doc = "4: Positive edge."]
    PosEdge = 4,
    #[doc = "5: High level."]
    High    = 5,
    #[doc = "6: Stop condition."]
    Stop    = 6,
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
            2 => Some(SCL_STATE_LAST::NegEdge),
            3 => Some(SCL_STATE_LAST::Low),
            4 => Some(SCL_STATE_LAST::PosEdge),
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
    #[doc = "Start condition."]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == SCL_STATE_LAST::Start
    }
    #[doc = "Negative edge."]
    #[inline(always)]
    pub fn is_neg_edge(&self) -> bool {
        *self == SCL_STATE_LAST::NegEdge
    }
    #[doc = "Low level."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == SCL_STATE_LAST::Low
    }
    #[doc = "Positive edge."]
    #[inline(always)]
    pub fn is_pos_edge(&self) -> bool {
        *self == SCL_STATE_LAST::PosEdge
    }
    #[doc = "High level."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == SCL_STATE_LAST::High
    }
    #[doc = "Stop condition."]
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
    #[doc = "Bit 0 - This register stores the value of ACK bit."]
    #[inline(always)]
    pub fn ack_rec(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - when in slave mode 1: master read slave 0: master write slave."]
    #[inline(always)]
    pub fn slave_rw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - when I2C takes more than time_out_reg clocks to receive a data then this register changes to high level."]
    #[inline(always)]
    pub fn time_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - when I2C lost control of SDA line this register changes to high level."]
    #[inline(always)]
    pub fn arb_lost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1:I2C bus is busy transferring data. 0:I2C bus is in idle state."]
    #[inline(always)]
    pub fn bus_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - when configured as i2c slave and the address send by master is equal to slave's address then this bit will be high level."]
    #[inline(always)]
    pub fn slave_addressed(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This register changes to high level when one byte is transferred."]
    #[inline(always)]
    pub fn byte_trans(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:13 - This register represent the amount of data need to send."]
    #[inline(always)]
    pub fn rxfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 18:23 - This register stores the amount of received data in ram."]
    #[inline(always)]
    pub fn txfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
    #[doc = "Bits 24:26 - This register stores the value of state machine for i2c module. 3'h0: SCL_MAIN_IDLE 3'h1: SCL_ADDRESS_SHIFT 3'h2: SCL_ACK_ADDRESS 3'h3: SCL_RX_DATA 3'h4 SCL_TX_DATA 3'h5:SCL_SEND_ACK 3'h6:SCL_WAIT_ACK"]
    #[inline(always)]
    pub fn scl_main_state_last(&self) -> crate::FieldReader<SCL_MAIN_STATE_LAST> {
        <crate::FieldReader<SCL_MAIN_STATE_LAST>>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - This register stores the value of state machine to produce SCL. 3'h0: SCL_IDLE 3'h1:SCL_START 3'h2:SCL_LOW_EDGE 3'h3: SCL_LOW 3'h4:SCL_HIGH_EDGE 3'h5:SCL_HIGH 3'h6:SCL_STOP"]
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
