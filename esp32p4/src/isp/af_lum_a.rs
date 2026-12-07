#[doc = "Register `AF_LUM_A` reader"]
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
    #[doc = "Bits 0:27 - this field represents the result of accumulation of pix light of focus window a"]
    #[inline(always)]
    pub fn af_luma(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
#[doc = "`AF_LUM_A` register"]
pub struct AF_LUM_A_SPEC;
unsafe impl crate::RegisterSpec for AF_LUM_A_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
