#[doc = "Register `L1_CACHE_DATA_MEM_ACS_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_DATA_MEM_ACS_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable the configuration bus to read the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the configuration bus to write the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to enable the configuration bus to read the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether to enable the configuration bus to write the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether to enable the configuration bus to read the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures whether to enable the configuration bus to write the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the configuration bus to read the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_rd_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the configuration bus to write the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_wr_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 4 - Configures whether to enable the configuration bus to read the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_rd_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether to enable the configuration bus to write the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_wr_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_data_mem_rd_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_data_mem_wr_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_data_mem_rd_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_data_mem_wr_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 16 - Configures whether to enable the configuration bus to read the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_rd_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether to enable the configuration bus to write the L1 cache data memory.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_wr_en(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 17)
    }
}
#[doc = "`L1_CACHE_DATA_MEM_ACS_CONF` register"]
pub struct L1_CACHE_DATA_MEM_ACS_CONF_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_DATA_MEM_ACS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
