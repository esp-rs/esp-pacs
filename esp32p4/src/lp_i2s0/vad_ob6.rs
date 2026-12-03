#[doc = "Register `VAD_OB6` reader"]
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
    #[doc = "Bits 0:31 - Reg threshold observe signal"]
    #[inline(always)]
    pub fn threshold_ob(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`VAD_OB6` register"]
pub struct VAD_OB6_SPEC;
unsafe impl crate::RegisterSpec for VAD_OB6_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
