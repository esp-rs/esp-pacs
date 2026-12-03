#[doc = "Register `L1_CACHE_PRELOCK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_PRELOCK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether to enable the prelocking function in Section 0 of the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_prelock_sct0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the prelocking function in Section 1 of the L1 cache. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_prelock_sct1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - The bit is used to set the gid of l1 Cache prelock."]
    #[inline(always)]
    pub fn l1_cache_prelock_rgid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the prelocking function in Section 0 of the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_prelock_sct0_en(&mut self) -> crate::BitWriter<'_, L1_CACHE_PRELOCK_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_PRELOCK_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the prelocking function in Section 1 of the L1 cache. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_prelock_sct1_en(&mut self) -> crate::BitWriter<'_, L1_CACHE_PRELOCK_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_PRELOCK_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:5 - The bit is used to set the gid of l1 Cache prelock."]
    #[inline(always)]
    pub fn l1_cache_prelock_rgid(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_CACHE_PRELOCK_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, L1_CACHE_PRELOCK_CONF_SPEC, 4>>::new(self, 2)
    }
}
#[doc = "`L1_CACHE_PRELOCK_CONF` register"]
pub struct L1_CACHE_PRELOCK_CONF_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_PRELOCK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
