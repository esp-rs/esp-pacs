#[doc = "Register `SEL_AG2_COUNTER5` reader"]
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
    #[doc = "Bits 0:31 - The result for sel agent metric measured in this counter, \\[15:0\\] is min result, and \\[31:16\\] is max result"]
    #[inline(always)]
    pub fn result(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`SEL_AG2_COUNTER5` register"]
pub struct SEL_AG2_COUNTER5_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG2_COUNTER5_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
