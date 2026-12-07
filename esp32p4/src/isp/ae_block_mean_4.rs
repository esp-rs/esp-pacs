#[doc = "Register `AE_BLOCK_MEAN_4` reader"]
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
    #[doc = "Bits 0:7 - this field configures block34 Y mean data"]
    #[inline(always)]
    pub fn ae_b34_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures block33 Y mean data"]
    #[inline(always)]
    pub fn ae_b33_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures block32 Y mean data"]
    #[inline(always)]
    pub fn ae_b32_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures block31 Y mean data"]
    #[inline(always)]
    pub fn ae_b31_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`AE_BLOCK_MEAN_4` register"]
pub struct AE_BLOCK_MEAN_4_SPEC;
unsafe impl crate::RegisterSpec for AE_BLOCK_MEAN_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
