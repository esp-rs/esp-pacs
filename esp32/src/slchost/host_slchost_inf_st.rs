#[doc = "Register `HOST_SLCHOST_INF_ST` reader"]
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
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn host_sdio20_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9"]
    #[inline(always)]
    pub fn host_sdio_neg_samp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14"]
    #[inline(always)]
    pub fn host_sdio_quick_in(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
}
#[doc = "`HOST_SLCHOST_INF_ST` register"]
pub struct HOST_SLCHOST_INF_ST_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_INF_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
