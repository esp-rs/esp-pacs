#[doc = "Register `CACHE_ACS_CNT_INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn ibus2_ovf_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn ibus3_ovf_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to clear counters overflow interrupt and counters in DCache due to bus0 accesses DCache."]
    #[inline(always)]
    pub fn bus0_ovf_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to clear counters overflow interrupt and counters in DCache due to bus1 accesses DCache."]
    #[inline(always)]
    pub fn bus1_ovf_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 5)
    }
}
#[doc = "`CACHE_ACS_CNT_INT_CLR` register"]
pub struct CACHE_ACS_CNT_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ACS_CNT_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
