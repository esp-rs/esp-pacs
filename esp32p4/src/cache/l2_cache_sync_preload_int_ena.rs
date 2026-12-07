#[doc = "Register `L2_CACHE_SYNC_PRELOAD_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_CACHE_SYNC_PRELOAD_INT_ENA` writer"]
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
    #[doc = "Bit 5 - The bit is used to enable interrupt of L2-Cache preload-operation done."]
    #[inline(always)]
    pub fn l2_cache_pld_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 12 - The bit is used to enable interrupt of L2-Cache preload-operation error."]
    #[inline(always)]
    pub fn l2_cache_pld_err_int_ena(&self) -> crate::BitReader {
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
    #[doc = "Bit 5 - The bit is used to enable interrupt of L2-Cache preload-operation done."]
    #[inline(always)]
    pub fn l2_cache_pld_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 12 - The bit is used to enable interrupt of L2-Cache preload-operation error."]
    #[inline(always)]
    pub fn l2_cache_pld_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 12)
    }
}
#[doc = "`L2_CACHE_SYNC_PRELOAD_INT_ENA` register"]
pub struct L2_CACHE_SYNC_PRELOAD_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for L2_CACHE_SYNC_PRELOAD_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
