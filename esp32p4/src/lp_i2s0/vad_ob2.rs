#[doc = "Register `VAD_OB2` reader"]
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
    #[doc = "Bits 0:31 - Reg noise_amp observe signal"]
    #[inline(always)]
    pub fn noise_amp_ob(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`VAD_OB2` register"]
pub struct VAD_OB2_SPEC;
unsafe impl crate::RegisterSpec for VAD_OB2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
