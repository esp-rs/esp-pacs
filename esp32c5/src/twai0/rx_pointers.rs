#[doc = "Register `RX_POINTERS` reader"]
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
    #[doc = "Bits 0:11 - Write pointer position in RX buffer. Upon store of received frame write pointer is updated."]
    #[inline(always)]
    pub fn rx_wpp(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - Read pointer position in RX buffer. Upon read of received frame read pointer is updated."]
    #[inline(always)]
    pub fn rx_rpp(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
#[doc = "`RX_POINTERS` register"]
pub struct RX_POINTERS_SPEC;
unsafe impl crate::RegisterSpec for RX_POINTERS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
