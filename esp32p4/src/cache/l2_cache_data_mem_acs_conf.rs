#[doc = "Register `L2_CACHE_DATA_MEM_ACS_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_CACHE_DATA_MEM_ACS_CONF` writer"]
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
    #[doc = "Bit 20 - The bit is used to enable config-bus read L2-Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn l2_cache_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - The bit is used to enable config-bus write L2-Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn l2_cache_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 20 - The bit is used to enable config-bus read L2-Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn l2_cache_data_mem_rd_en(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - The bit is used to enable config-bus write L2-Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn l2_cache_data_mem_wr_en(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_DATA_MEM_ACS_CONF_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_DATA_MEM_ACS_CONF_SPEC>>::new(self, 21)
    }
}
#[doc = "`L2_CACHE_DATA_MEM_ACS_CONF` register"]
pub struct L2_CACHE_DATA_MEM_ACS_CONF_SPEC;
unsafe impl crate::RegisterSpec for L2_CACHE_DATA_MEM_ACS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0030_0000;
}
