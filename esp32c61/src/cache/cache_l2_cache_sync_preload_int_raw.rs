#[doc = "Register `CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW` writer"]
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
    #[doc = "Bit 5 - The raw bit of the interrupt that occurs only when L2-Cache preload-operation is done."]
    #[inline(always)]
    pub fn cache_l2_cache_pld_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 12 - The raw bit of the interrupt that occurs only when L2-Cache preload-operation error occurs."]
    #[inline(always)]
    pub fn cache_l2_cache_pld_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 5 - The raw bit of the interrupt that occurs only when L2-Cache preload-operation is done."]
    #[inline(always)]
    pub fn cache_l2_cache_pld_done_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 12 - The raw bit of the interrupt that occurs only when L2-Cache preload-operation error occurs."]
    #[inline(always)]
    pub fn cache_l2_cache_pld_err_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 12)
    }
}
#[doc = "`CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW` register"]
pub struct CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_SYNC_PRELOAD_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
