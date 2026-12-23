#[doc = "Register `SR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "This field indicates the states of the I2C module state machine. 0: Idle, 1: Address shift, 2: ACK address, 3: Rx data, 4: Tx data, 5: Send ACK, 6: Wait ACK\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCL_MAIN_STATE {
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
impl From<SCL_MAIN_STATE> for u8 {
    #[inline(always)]
    fn from(variant: SCL_MAIN_STATE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCL_MAIN_STATE {
    type Ux = u8;
}
impl crate::IsEnum for SCL_MAIN_STATE {}
impl crate::FieldReader<SCL_MAIN_STATE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SCL_MAIN_STATE> {
        match self.bits {
            0 => Some(SCL_MAIN_STATE::Idle),
            1 => Some(SCL_MAIN_STATE::AddressShift),
            2 => Some(SCL_MAIN_STATE::AckAddress),
            3 => Some(SCL_MAIN_STATE::RxData),
            4 => Some(SCL_MAIN_STATE::TxData),
            5 => Some(SCL_MAIN_STATE::SendAck),
            6 => Some(SCL_MAIN_STATE::WaitAck),
            _ => None,
        }
    }
    #[doc = "Idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == SCL_MAIN_STATE::Idle
    }
    #[doc = "Address shift."]
    #[inline(always)]
    pub fn is_address_shift(&self) -> bool {
        *self == SCL_MAIN_STATE::AddressShift
    }
    #[doc = "ACK address."]
    #[inline(always)]
    pub fn is_ack_address(&self) -> bool {
        *self == SCL_MAIN_STATE::AckAddress
    }
    #[doc = "RX data."]
    #[inline(always)]
    pub fn is_rx_data(&self) -> bool {
        *self == SCL_MAIN_STATE::RxData
    }
    #[doc = "TX data."]
    #[inline(always)]
    pub fn is_tx_data(&self) -> bool {
        *self == SCL_MAIN_STATE::TxData
    }
    #[doc = "Send ACK."]
    #[inline(always)]
    pub fn is_send_ack(&self) -> bool {
        *self == SCL_MAIN_STATE::SendAck
    }
    #[doc = "Wait ACK."]
    #[inline(always)]
    pub fn is_wait_ack(&self) -> bool {
        *self == SCL_MAIN_STATE::WaitAck
    }
}
#[doc = "This field indicates the states of the state machine used to produce SCL.0: Idle, 1: Start, 2: Negative edge, 3: Low, 4: Positive edge, 5: High, 6: Stop\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCL_STATE {
    #[doc = "0: Idle."]
    Idle    = 0,
    #[doc = "1: Start."]
    Start   = 1,
    #[doc = "2: Negative edge."]
    NegEdge = 2,
    #[doc = "3: Low."]
    Low     = 3,
    #[doc = "4: Positive edge."]
    PosEdge = 4,
    #[doc = "5: High."]
    High    = 5,
    #[doc = "6: Stop."]
    Stop    = 6,
}
impl From<SCL_STATE> for u8 {
    #[inline(always)]
    fn from(variant: SCL_STATE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCL_STATE {
    type Ux = u8;
}
impl crate::IsEnum for SCL_STATE {}
impl crate::FieldReader<SCL_STATE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SCL_STATE> {
        match self.bits {
            0 => Some(SCL_STATE::Idle),
            1 => Some(SCL_STATE::Start),
            2 => Some(SCL_STATE::NegEdge),
            3 => Some(SCL_STATE::Low),
            4 => Some(SCL_STATE::PosEdge),
            5 => Some(SCL_STATE::High),
            6 => Some(SCL_STATE::Stop),
            _ => None,
        }
    }
    #[doc = "Idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == SCL_STATE::Idle
    }
    #[doc = "Start."]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == SCL_STATE::Start
    }
    #[doc = "Negative edge."]
    #[inline(always)]
    pub fn is_neg_edge(&self) -> bool {
        *self == SCL_STATE::NegEdge
    }
    #[doc = "Low."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == SCL_STATE::Low
    }
    #[doc = "Positive edge."]
    #[inline(always)]
    pub fn is_pos_edge(&self) -> bool {
        *self == SCL_STATE::PosEdge
    }
    #[doc = "High."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == SCL_STATE::High
    }
    #[doc = "Stop."]
    #[inline(always)]
    pub fn is_stop(&self) -> bool {
        *self == SCL_STATE::Stop
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - The received ACK value in master mode or slave mode. 0: ACK, 1: NACK."]
    #[inline(always)]
    pub fn resp_rec(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 3 - When the I2C controller loses control of SCL line, this register changes to 1."]
    #[inline(always)]
    pub fn arb_lost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1: the I2C bus is busy transferring data, 0: the I2C bus is in idle state."]
    #[inline(always)]
    pub fn bus_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:12 - This field represents the amount of data needed to be sent."]
    #[inline(always)]
    pub fn rxfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 18:22 - This field stores the amount of received data in RAM."]
    #[inline(always)]
    pub fn txfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
    #[doc = "Bits 24:26 - This field indicates the states of the I2C module state machine. 0: Idle, 1: Address shift, 2: ACK address, 3: Rx data, 4: Tx data, 5: Send ACK, 6: Wait ACK"]
    #[inline(always)]
    pub fn scl_main_state_last(&self) -> crate::FieldReader<SCL_MAIN_STATE> {
        <crate::FieldReader<SCL_MAIN_STATE>>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - This field indicates the states of the state machine used to produce SCL.0: Idle, 1: Start, 2: Negative edge, 3: Low, 4: Positive edge, 5: High, 6: Stop"]
    #[inline(always)]
    pub fn scl_state_last(&self) -> crate::FieldReader<SCL_STATE> {
        <crate::FieldReader<SCL_STATE>>::new(((self.bits >> 28) & 7) as u8)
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
