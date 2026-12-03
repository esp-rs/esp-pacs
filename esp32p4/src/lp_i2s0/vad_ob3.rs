#[doc = "Register `VAD_OB3` reader"]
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
    #[doc = "Bits 0:31 - Reg noise_mean observe signal"]
    #[inline(always)]
    pub fn noise_mean_ob(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`VAD_OB3` register"]
pub struct VAD_OB3_SPEC;
unsafe impl crate::RegisterSpec for VAD_OB3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
