#[doc = "Register `AF_SUM_B` reader"]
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
    #[doc = "Bits 0:29 - this field represents the result of accumulation of pix grad of focus window b"]
    #[inline(always)]
    pub fn af_sumb(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x3fff_ffff)
    }
}
#[doc = "`AF_SUM_B` register"]
pub struct AF_SUM_B_SPEC;
unsafe impl crate::RegisterSpec for AF_SUM_B_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
