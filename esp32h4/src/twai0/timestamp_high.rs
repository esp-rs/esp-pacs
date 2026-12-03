#[doc = "Register `TIMESTAMP_HIGH` reader"]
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
    #[doc = "Bits 0:31 - Bits 63:32 of time base."]
    #[inline(always)]
    pub fn timestamp_high(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`TIMESTAMP_HIGH` register"]
pub struct TIMESTAMP_HIGH_SPEC;
unsafe impl crate::RegisterSpec for TIMESTAMP_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
