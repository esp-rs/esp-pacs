#[doc = "Register `L1_CACHE_FREEZE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_FREEZE_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable freeze operation on L1-ICache0. It can be cleared by software."]
    #[inline(always)]
    pub fn l1_icache0_freeze_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to configure mode of freeze operation L1-ICache0. 0: a miss-access will not stuck. 1: a miss-access will stuck."]
    #[inline(always)]
    pub fn l1_icache0_freeze_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to indicate whether freeze operation on L1-ICache0 is finished or not. 0: not finished. 1: finished."]
    #[inline(always)]
    pub fn l1_icache0_freeze_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to enable freeze operation on L1-ICache1. It can be cleared by software."]
    #[inline(always)]
    pub fn l1_icache1_freeze_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The bit is used to configure mode of freeze operation L1-ICache1. 0: a miss-access will not stuck. 1: a miss-access will stuck."]
    #[inline(always)]
    pub fn l1_icache1_freeze_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The bit is used to indicate whether freeze operation on L1-ICache1 is finished or not. 0: not finished. 1: finished."]
    #[inline(always)]
    pub fn l1_icache1_freeze_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_freeze_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_freeze_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_freeze_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_freeze_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_freeze_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_freeze_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether to enable freeze operation in the L1 cache. It can be cleared by software.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_freeze_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures the freeze mode in the L1 cache.\\\\ 0: If a read hits, the data is returned; if a write hits, the cache is updated; if a miss occurs, the access is not responded to.\\\\ 1: All accesses are responded to directly; for reads, zero is returned, and for writes, the cache is not updated.\\\\"]
    #[inline(always)]
    pub fn l1_cache_freeze_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents whether the freeze operation in L1 cache is finished.\\\\ 0: Not finished\\\\ 1: Finished\\\\"]
    #[inline(always)]
    pub fn l1_cache_freeze_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to enable freeze operation on L1-ICache0. It can be cleared by software."]
    #[inline(always)]
    pub fn l1_icache0_freeze_en(&mut self) -> crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to configure mode of freeze operation L1-ICache0. 0: a miss-access will not stuck. 1: a miss-access will stuck."]
    #[inline(always)]
    pub fn l1_icache0_freeze_mode(&mut self) -> crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 4 - The bit is used to enable freeze operation on L1-ICache1. It can be cleared by software."]
    #[inline(always)]
    pub fn l1_icache1_freeze_en(&mut self) -> crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to configure mode of freeze operation L1-ICache1. 0: a miss-access will not stuck. 1: a miss-access will stuck."]
    #[inline(always)]
    pub fn l1_icache1_freeze_mode(&mut self) -> crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 16 - Configures whether to enable freeze operation in the L1 cache. It can be cleared by software.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_freeze_en(&mut self) -> crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures the freeze mode in the L1 cache.\\\\ 0: If a read hits, the data is returned; if a write hits, the cache is updated; if a miss occurs, the access is not responded to.\\\\ 1: All accesses are responded to directly; for reads, zero is returned, and for writes, the cache is not updated.\\\\"]
    #[inline(always)]
    pub fn l1_cache_freeze_mode(&mut self) -> crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_FREEZE_CTRL_SPEC>>::new(self, 17)
    }
}
#[doc = "`L1_CACHE_FREEZE_CTRL` register"]
pub struct L1_CACHE_FREEZE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_FREEZE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
