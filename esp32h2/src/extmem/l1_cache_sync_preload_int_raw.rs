#[doc = "Register `L1_CACHE_SYNC_PRELOAD_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_SYNC_PRELOAD_INT_RAW` writer"]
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
    #[doc = "Bit 0 - The raw bit of the interrupt that occurs only when L1-ICache0 preload-operation is done."]
    #[inline(always)]
    pub fn l1_icache0_pld_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw bit of the interrupt that occurs only when L1-ICache1 preload-operation is done."]
    #[inline(always)]
    pub fn l1_icache1_pld_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The raw bit of the interrupt that occurs only when L1-Cache preload-operation is done."]
    #[inline(always)]
    pub fn l1_cache_pld_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - The raw bit of the interrupt that occurs only when Cache sync-operation is done."]
    #[inline(always)]
    pub fn cache_sync_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The raw bit of the interrupt that occurs only when L1-ICache0 preload-operation error occurs."]
    #[inline(always)]
    pub fn l1_icache0_pld_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The raw bit of the interrupt that occurs only when L1-ICache1 preload-operation error occurs."]
    #[inline(always)]
    pub fn l1_icache1_pld_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The raw bit of the interrupt that occurs only when L1-Cache preload-operation error occurs."]
    #[inline(always)]
    pub fn l1_cache_pld_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - The raw bit of the interrupt that occurs only when Cache sync-operation error occurs."]
    #[inline(always)]
    pub fn cache_sync_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The raw bit of the interrupt that occurs only when L1-ICache0 preload-operation is done."]
    #[inline(always)]
    pub fn l1_icache0_pld_done_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The raw bit of the interrupt that occurs only when L1-ICache1 preload-operation is done."]
    #[inline(always)]
    pub fn l1_icache1_pld_done_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_done_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_done_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The raw bit of the interrupt that occurs only when L1-Cache preload-operation is done."]
    #[inline(always)]
    pub fn l1_cache_pld_done_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - The raw bit of the interrupt that occurs only when Cache sync-operation is done."]
    #[inline(always)]
    pub fn cache_sync_done_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The raw bit of the interrupt that occurs only when L1-ICache0 preload-operation error occurs."]
    #[inline(always)]
    pub fn l1_icache0_pld_err_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The raw bit of the interrupt that occurs only when L1-ICache1 preload-operation error occurs."]
    #[inline(always)]
    pub fn l1_icache1_pld_err_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_err_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_err_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The raw bit of the interrupt that occurs only when L1-Cache preload-operation error occurs."]
    #[inline(always)]
    pub fn l1_cache_pld_err_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 13 - The raw bit of the interrupt that occurs only when Cache sync-operation error occurs."]
    #[inline(always)]
    pub fn cache_sync_err_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>>::new(self, 13)
    }
}
#[doc = "`L1_CACHE_SYNC_PRELOAD_INT_RAW` register"]
pub struct L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_SYNC_PRELOAD_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
