#[doc = "Register `CACHE_ACS_CNT_CLR` writer"]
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
    #[doc = "Bit 0 - The bit is used to clear dcache counter."]
    #[inline(always)]
    pub fn dcache_acs_cnt_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear icache counter."]
    #[inline(always)]
    pub fn icache_acs_cnt_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_CLR_SPEC>>::new(self, 1)
    }
}
#[doc = "`CACHE_ACS_CNT_CLR` register"]
pub struct CACHE_ACS_CNT_CLR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ACS_CNT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
