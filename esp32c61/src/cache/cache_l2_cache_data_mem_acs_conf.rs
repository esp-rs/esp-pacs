#[doc = "Register `CACHE_L2_CACHE_DATA_MEM_ACS_CONF` reader"]
#[repr(transparent)]
pub struct R {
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
    pub fn cache_l2_cache_data_mem_rd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - The bit is used to enable config-bus write L2-Cache data memoryory. 0: disable, 1: enable."]
    #[inline(always)]
    pub fn cache_l2_cache_data_mem_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
#[doc = "`CACHE_L2_CACHE_DATA_MEM_ACS_CONF` register"]
pub struct CACHE_L2_CACHE_DATA_MEM_ACS_CONF_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_DATA_MEM_ACS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
