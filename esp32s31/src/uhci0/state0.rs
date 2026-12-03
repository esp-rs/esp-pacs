#[doc = "Register `STATE0` reader"]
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
    #[doc = "Bits 0:2 - Represents the error type when DMA has received a packet with error.\\\\ 0: Invalid. No effect\\\\ 1: Checksum error in the HCI packet\\\\ 2: Sequence number error in the HCI packet\\\\ 3: CRC bit error in the HCI packet\\\\ 4: 0xC0 is found but the received HCI packet is not complete\\ 5: 0xC0 is not found when the HCI packet has been received\\\\ 6: CRC check error\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn rx_err_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Represents the UHCI decoder status."]
    #[inline(always)]
    pub fn decode_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
#[doc = "`STATE0` register"]
pub struct STATE0_SPEC;
unsafe impl crate::RegisterSpec for STATE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
