#[doc = "Register `L1_CACHE_SYNC_PRELOAD_INT_CLR` writer"]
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
    #[doc = "Bit 0 - The bit is used to clear interrupt that occurs only when L1-ICache0 preload-operation is done."]
    #[inline(always)]
    pub fn l1_icache0_pld_done_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear interrupt that occurs only when L1-ICache1 preload-operation is done."]
    #[inline(always)]
    pub fn l1_icache1_pld_done_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_done_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_done_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to clear interrupt that occurs only when L1-DCache preload-operation is done."]
    #[inline(always)]
    pub fn l1_dcache_pld_done_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - The bit is used to clear interrupt that occurs only when Cache sync-operation is done."]
    #[inline(always)]
    pub fn sync_done_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The bit is used to clear interrupt of L1-ICache0 preload-operation error."]
    #[inline(always)]
    pub fn l1_icache0_pld_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The bit is used to clear interrupt of L1-ICache1 preload-operation error."]
    #[inline(always)]
    pub fn l1_icache1_pld_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The bit is used to clear interrupt of L1-DCache preload-operation error."]
    #[inline(always)]
    pub fn l1_dcache_pld_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 13 - The bit is used to clear interrupt of Cache sync-operation error."]
    #[inline(always)]
    pub fn sync_err_int_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 13)
    }
}
#[doc = "`L1_CACHE_SYNC_PRELOAD_INT_CLR` register"]
pub struct L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_SYNC_PRELOAD_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
