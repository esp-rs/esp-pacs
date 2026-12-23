#[doc = "Register `TX_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Status of TXT buffer 1. 0b0000 - TXT_NOT_EXIST - TXT buffer does not exist in the core (applies only to TXT buffers 3-8, when CTU CAN FD was synthesized with less than 8 TXT buffers). 0b0001 - TXT_RDY - TXT buffer is in \"Ready\" state, it is waiting for CTU CAN FD to start transmission from it. 0b0010 - TXT_TRAN - TXT buffer is in \"TX in progress\" state. CTU CAN FD is transmitting frame. 0b0011 - TXT_ABTP - TXT buffer is in \"Abort in progress\" state. 0b0100 - TXT_TOK - TXT buffer is in \"TX OK\" state. 0b0110 - TXT_ERR - TXT buffer is in \"Failed\" state. 0b0111 - TXT_ABT - TXT buffer is in \"Aborted\" state. 0b1000 - TXT_ETY - TXT buffer is in \"Empty\" state.\n\nValue on reset: 8"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TX_BUF_STATE {
    #[doc = "0: TX buffer does not exist in the core."]
    NotExist        = 0,
    #[doc = "1: TX buffer is ready and waiting for transmission."]
    Ready           = 1,
    #[doc = "2: TX buffer is currently transmitting."]
    Transmitting    = 2,
    #[doc = "3: TX buffer abort is in progress."]
    AbortInProgress = 3,
    #[doc = "4: TX buffer transmitted successfully."]
    TxOk            = 4,
    #[doc = "6: TX buffer transmission failed."]
    Error           = 6,
    #[doc = "7: TX buffer transmission aborted."]
    Aborted         = 7,
    #[doc = "8: TX buffer is empty."]
    Empty           = 8,
}
impl From<TX_BUF_STATE> for u8 {
    #[inline(always)]
    fn from(variant: TX_BUF_STATE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TX_BUF_STATE {
    type Ux = u8;
}
impl crate::IsEnum for TX_BUF_STATE {}
impl crate::FieldReader<TX_BUF_STATE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TX_BUF_STATE> {
        match self.bits {
            0 => Some(TX_BUF_STATE::NotExist),
            1 => Some(TX_BUF_STATE::Ready),
            2 => Some(TX_BUF_STATE::Transmitting),
            3 => Some(TX_BUF_STATE::AbortInProgress),
            4 => Some(TX_BUF_STATE::TxOk),
            6 => Some(TX_BUF_STATE::Error),
            7 => Some(TX_BUF_STATE::Aborted),
            8 => Some(TX_BUF_STATE::Empty),
            _ => None,
        }
    }
    #[doc = "TX buffer does not exist in the core."]
    #[inline(always)]
    pub fn is_not_exist(&self) -> bool {
        *self == TX_BUF_STATE::NotExist
    }
    #[doc = "TX buffer is ready and waiting for transmission."]
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == TX_BUF_STATE::Ready
    }
    #[doc = "TX buffer is currently transmitting."]
    #[inline(always)]
    pub fn is_transmitting(&self) -> bool {
        *self == TX_BUF_STATE::Transmitting
    }
    #[doc = "TX buffer abort is in progress."]
    #[inline(always)]
    pub fn is_abort_in_progress(&self) -> bool {
        *self == TX_BUF_STATE::AbortInProgress
    }
    #[doc = "TX buffer transmitted successfully."]
    #[inline(always)]
    pub fn is_tx_ok(&self) -> bool {
        *self == TX_BUF_STATE::TxOk
    }
    #[doc = "TX buffer transmission failed."]
    #[inline(always)]
    pub fn is_error(&self) -> bool {
        *self == TX_BUF_STATE::Error
    }
    #[doc = "TX buffer transmission aborted."]
    #[inline(always)]
    pub fn is_aborted(&self) -> bool {
        *self == TX_BUF_STATE::Aborted
    }
    #[doc = "TX buffer is empty."]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        *self == TX_BUF_STATE::Empty
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Status of TXT buffer 1. 0b0000 - TXT_NOT_EXIST - TXT buffer does not exist in the core (applies only to TXT buffers 3-8, when CTU CAN FD was synthesized with less than 8 TXT buffers). 0b0001 - TXT_RDY - TXT buffer is in \"Ready\" state, it is waiting for CTU CAN FD to start transmission from it. 0b0010 - TXT_TRAN - TXT buffer is in \"TX in progress\" state. CTU CAN FD is transmitting frame. 0b0011 - TXT_ABTP - TXT buffer is in \"Abort in progress\" state. 0b0100 - TXT_TOK - TXT buffer is in \"TX OK\" state. 0b0110 - TXT_ERR - TXT buffer is in \"Failed\" state. 0b0111 - TXT_ABT - TXT buffer is in \"Aborted\" state. 0b1000 - TXT_ETY - TXT buffer is in \"Empty\" state."]
    #[inline(always)]
    pub fn txtb0_state(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Status of TXT buffer 2. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx2s(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Status of TXT buffer 3. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx3s(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Status of TXT buffer 4. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx4s(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Status of TXT buffer 5. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx5s(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Status of TXT buffer 6. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx6s(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Status of TXT buffer 7. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx7s(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Status of TXT buffer 8. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx8s(&self) -> crate::FieldReader<TX_BUF_STATE> {
        <crate::FieldReader<TX_BUF_STATE>>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`TX_STATUS` register"]
pub struct TX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for TX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x8888;
}
