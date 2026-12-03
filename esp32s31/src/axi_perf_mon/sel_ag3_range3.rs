#[doc = "Register `SEL_AG3_RANGE3` reader"]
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
    #[doc = "Bits 0:15 - The interval statistics results in this counter for sel agent"]
    #[inline(always)]
    pub fn result(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`SEL_AG3_RANGE3` register"]
pub struct SEL_AG3_RANGE3_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG3_RANGE3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
