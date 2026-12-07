#[doc = "Register `L1_CACHE_SYNC_PRELOAD_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_SYNC_PRELOAD_INT_ENA` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable interrupt of L1-ICache0 preload-operation. If preload operation is done, interrupt occurs."]
    #[inline(always)]
    pub fn l1_icache0_pld_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable interrupt of L1-ICache1 preload-operation. If preload operation is done, interrupt occurs."]
    #[inline(always)]
    pub fn l1_icache1_pld_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt of L1-DCache preload-operation. If preload operation is done, interrupt occurs."]
    #[inline(always)]
    pub fn l1_dcache_pld_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - The bit is used to enable interrupt of Cache sync-operation done."]
    #[inline(always)]
    pub fn sync_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The bit is used to enable interrupt of L1-ICache0 preload-operation error."]
    #[inline(always)]
    pub fn l1_icache0_pld_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The bit is used to enable interrupt of L1-ICache1 preload-operation error."]
    #[inline(always)]
    pub fn l1_icache1_pld_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The bit is used to enable interrupt of L1-DCache preload-operation error."]
    #[inline(always)]
    pub fn l1_dcache_pld_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - The bit is used to enable interrupt of Cache sync-operation error."]
    #[inline(always)]
    pub fn sync_err_int_ena(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The bit is used to enable interrupt of L1-ICache0 preload-operation. If preload operation is done, interrupt occurs."]
    #[inline(always)]
    pub fn l1_icache0_pld_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to enable interrupt of L1-ICache1 preload-operation. If preload operation is done, interrupt occurs."]
    #[inline(always)]
    pub fn l1_icache1_pld_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt of L1-DCache preload-operation. If preload operation is done, interrupt occurs."]
    #[inline(always)]
    pub fn l1_dcache_pld_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - The bit is used to enable interrupt of Cache sync-operation done."]
    #[inline(always)]
    pub fn sync_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The bit is used to enable interrupt of L1-ICache0 preload-operation error."]
    #[inline(always)]
    pub fn l1_icache0_pld_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The bit is used to enable interrupt of L1-ICache1 preload-operation error."]
    #[inline(always)]
    pub fn l1_icache1_pld_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The bit is used to enable interrupt of L1-DCache preload-operation error."]
    #[inline(always)]
    pub fn l1_dcache_pld_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 13 - The bit is used to enable interrupt of Cache sync-operation error."]
    #[inline(always)]
    pub fn sync_err_int_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>>::new(self, 13)
    }
}
#[doc = "`L1_CACHE_SYNC_PRELOAD_INT_ENA` register"]
pub struct L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_SYNC_PRELOAD_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
