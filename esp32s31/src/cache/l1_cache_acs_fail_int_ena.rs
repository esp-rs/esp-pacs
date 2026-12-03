#[doc = "Register `L1_CACHE_ACS_FAIL_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_ACS_FAIL_INT_ENA` writer"]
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
    #[doc = "Bit 0 - Configures interrupt of access fail that occurs in L1-ICache0 due to cpu accesses L1-ICache0."]
    #[inline(always)]
    pub fn l1_icache0_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures interrupt of access fail that occurs in L1-ICache1 due to cpu accesses L1-ICache1."]
    #[inline(always)]
    pub fn l1_icache1_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures interrupt of access fail that occurs in L1-DCache due to cpu accesses L1-DCache."]
    #[inline(always)]
    pub fn l1_dcache_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures interrupt of access fail that occurs in L1-ICache0 due to cpu accesses L1-ICache0."]
    #[inline(always)]
    pub fn l1_icache0_fail_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures interrupt of access fail that occurs in L1-ICache1 due to cpu accesses L1-ICache1."]
    #[inline(always)]
    pub fn l1_icache1_fail_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_fail_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_fail_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures interrupt of access fail that occurs in L1-DCache due to cpu accesses L1-DCache."]
    #[inline(always)]
    pub fn l1_dcache_fail_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_INT_ENA_SPEC>>::new(self, 4)
    }
}
#[doc = "`L1_CACHE_ACS_FAIL_INT_ENA` register"]
pub struct L1_CACHE_ACS_FAIL_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_ACS_FAIL_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
