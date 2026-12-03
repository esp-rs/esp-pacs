#[doc = "Register `AE_BLOCK_MEAN_1` reader"]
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
    #[doc = "Bits 0:7 - this field configures block12 Y mean data"]
    #[inline(always)]
    pub fn ae_b12_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures block11 Y mean data"]
    #[inline(always)]
    pub fn ae_b11_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures block10 Y mean data"]
    #[inline(always)]
    pub fn ae_b10_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures block04 Y mean data"]
    #[inline(always)]
    pub fn ae_b04_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`AE_BLOCK_MEAN_1` register"]
pub struct AE_BLOCK_MEAN_1_SPEC;
unsafe impl crate::RegisterSpec for AE_BLOCK_MEAN_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
