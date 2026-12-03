#[doc = "Register `AE_BLOCK_MEAN_6` reader"]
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
    #[doc = "Bits 24:31 - this field configures block44 Y mean data"]
    #[inline(always)]
    pub fn ae_b44_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`AE_BLOCK_MEAN_6` register"]
pub struct AE_BLOCK_MEAN_6_SPEC;
unsafe impl crate::RegisterSpec for AE_BLOCK_MEAN_6_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
