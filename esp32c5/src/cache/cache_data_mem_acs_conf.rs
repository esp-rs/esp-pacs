#[doc = "Register `CACHE_DATA_MEM_ACS_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_DATA_MEM_ACS_CONF` writer"]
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
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn icache2_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn icache2_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 16 - The bit is used to enable config-bus read Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn cache_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - The bit is used to enable config-bus write Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn cache_data_mem_wr_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn icache2_data_mem_rd_en(&mut self) -> crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn icache2_data_mem_wr_en(&mut self) -> crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 16 - The bit is used to enable config-bus read Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn cache_data_mem_rd_en(&mut self) -> crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - The bit is used to enable config-bus write Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn cache_data_mem_wr_en(&mut self) -> crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 17)
    }
}
#[doc = "`CACHE_DATA_MEM_ACS_CONF` register"]
pub struct CACHE_DATA_MEM_ACS_CONF_SPEC;
unsafe impl crate::RegisterSpec for CACHE_DATA_MEM_ACS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
