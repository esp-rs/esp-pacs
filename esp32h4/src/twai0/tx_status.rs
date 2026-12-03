#[doc = "Register `TX_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Status of TXT buffer 1. 0b0000 - TXT_NOT_EXIST - TXT buffer does not exist in the core (applies only to TXT buffers 3-8, when CTU CAN FD was synthesized with less than 8 TXT buffers). 0b0001 - TXT_RDY - TXT buffer is in \"Ready\" state, it is waiting for CTU CAN FD to start transmission from it. 0b0010 - TXT_TRAN - TXT buffer is in \"TX in progress\" state. CTU CAN FD is transmitting frame. 0b0011 - TXT_ABTP - TXT buffer is in \"Abort in progress\" state. 0b0100 - TXT_TOK - TXT buffer is in \"TX OK\" state. 0b0110 - TXT_ERR - TXT buffer is in \"Failed\" state. 0b0111 - TXT_ABT - TXT buffer is in \"Aborted\" state. 0b1000 - TXT_ETY - TXT buffer is in \"Empty\" state."]
    #[inline(always)]
    pub fn txtb0_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Status of TXT buffer 2. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx2s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Status of TXT buffer 3. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx3s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Status of TXT buffer 4. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx4s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Status of TXT buffer 5. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx5s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Status of TXT buffer 6. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx6s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Status of TXT buffer 7. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx7s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Status of TXT buffer 8. Bit field meaning is analogous to TX1S."]
    #[inline(always)]
    pub fn tx8s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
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
