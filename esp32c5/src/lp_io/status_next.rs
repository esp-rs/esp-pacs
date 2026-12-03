#[doc = "Register `STATUS_NEXT` reader"]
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
    #[doc = "Bits 0:7 - Represents the interrupt source status of GPIO0 ~ GPIO7.\\\\ bit0 ~ bit7 are corresponding to GPIO0 ~ 7. Each bit represents:\\\\ 0: Interrupt source status is invalid.\\\\ 1: Interrupt source status is valid.\\\\ The interrupt here can be rising-edge triggered, falling-edge triggered, any edge triggered, or level triggered.\\\\"]
    #[inline(always)]
    pub fn status_interrupt_next(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`STATUS_NEXT` register"]
pub struct STATUS_NEXT_SPEC;
unsafe impl crate::RegisterSpec for STATUS_NEXT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
