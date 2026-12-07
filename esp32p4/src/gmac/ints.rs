#[doc = "Register `INTS` reader"]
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
    #[doc = "Bit 3 - This bit is set when a magic packet or remote wake-up frame is received in the power-down mode (see Bit\\[5\\] and Bit\\[6\\] in the PMT Control and Status Register). This bit is cleared when both Bits\\[6:5\\] are cleared because of a read operation to the PMT Control and Status register. This bit is valid only when you select the optional PMT module during core configuration."]
    #[inline(always)]
    pub fn pmtints(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 10 - When the Energy Efficient Ethernet feature is enabled this bit is set for any LPI state entry or exit in the MAC Transmitter or Receiver. This bit is cleared on reading Bit\\[0\\] of Register (LPI Control and Status Register)."]
    #[inline(always)]
    pub fn lpiis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
#[doc = "`INTS` register"]
pub struct INTS_SPEC;
unsafe impl crate::RegisterSpec for INTS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
