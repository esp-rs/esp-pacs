#[doc = "Register `PRO_CACHE_ACS_CNT_CLR` writer"]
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
    #[doc = "Bit 0 - The bit is used to clear dcache counter which include DC_PRELOAD_CNT_REG, DC_PRELOAD_EVICT_CNT_REG, DC_PRELOAD_MISS_CNT_REG, DBUS0-2_ABANDON_CNT_REG, DBUS0-2_ACS_WB_CNT_REG, DBUS0-2_ACS_MISS_CNT_REG and DBUS0-2_ACS_CNT_REG."]
    #[inline(always)]
    pub fn pro_dcache_acs_cnt_clr(&mut self) -> crate::BitWriter<'_, PRO_CACHE_ACS_CNT_CLR_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_ACS_CNT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear icache counter which include IC_PRELOAD_CNT_REG, IC_PRELOAD_MISS_CNT_REG, IBUS0-2_ABANDON_CNT_REG, IBUS0-2_ACS_MISS_CNT_REG and IBUS0-2_ACS_CNT_REG."]
    #[inline(always)]
    pub fn pro_icache_acs_cnt_clr(&mut self) -> crate::BitWriter<'_, PRO_CACHE_ACS_CNT_CLR_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_ACS_CNT_CLR_SPEC>>::new(self, 1)
    }
}
#[doc = "`PRO_CACHE_ACS_CNT_CLR` register"]
pub struct PRO_CACHE_ACS_CNT_CLR_SPEC;
unsafe impl crate::RegisterSpec for PRO_CACHE_ACS_CNT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
