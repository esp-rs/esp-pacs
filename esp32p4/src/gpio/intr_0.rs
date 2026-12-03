#[doc = "Register `INTR_0` reader"]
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
    #[doc = "Bits 0:31 - GPIO interrupt 0 status register for GPIO0-31"]
    #[inline(always)]
    pub fn int_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`INTR_0` register"]
pub struct INTR_0_SPEC;
unsafe impl crate::RegisterSpec for INTR_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
