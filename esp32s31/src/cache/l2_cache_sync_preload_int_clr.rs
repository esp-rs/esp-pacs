#[doc = "Register `L2_CACHE_SYNC_PRELOAD_INT_CLR` writer"]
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
    #[doc = "Bit 5 - The bit is used to clear interrupt that occurs only when L2-Cache preload-operation is done."]
    #[inline(always)]
    pub fn l2_cache_pld_done_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 12 - The bit is used to clear interrupt of L2-Cache preload-operation error."]
    #[inline(always)]
    pub fn l2_cache_pld_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>>::new(self, 12)
    }
}
#[doc = "`L2_CACHE_SYNC_PRELOAD_INT_CLR` register"]
pub struct L2_CACHE_SYNC_PRELOAD_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for L2_CACHE_SYNC_PRELOAD_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
