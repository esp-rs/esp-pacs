#[doc = "Register `CPU_ACS_CACHE_MEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_ACS_CACHE_MEM_CONF` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable CPU accessROMCache0 data mem path"]
    #[inline(always)]
    pub fn cpu_access_ac0_datamem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to enable CPU access ROMCache1 data mem path"]
    #[inline(always)]
    pub fn cpu_access_ac1_datamem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to enable CPU access ICache0 data mem path"]
    #[inline(always)]
    pub fn cpu_access_ic0_datamem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to enable CPU access ICache1 data mem path"]
    #[inline(always)]
    pub fn cpu_access_ic1_datamem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to enable CPU access DCache data mem path"]
    #[inline(always)]
    pub fn cpu_access_dc_datamem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set 1 to lock cpu acs mem data mem path configuration"]
    #[inline(always)]
    pub fn cpu_acs_cache_mem_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Set this bit to enable CPU access ICache0 data mem path"]
    #[inline(always)]
    pub fn cpu_access_ic0_datamem_en(
        &mut self,
    ) -> crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to enable CPU access ICache1 data mem path"]
    #[inline(always)]
    pub fn cpu_access_ic1_datamem_en(
        &mut self,
    ) -> crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to enable CPU access DCache data mem path"]
    #[inline(always)]
    pub fn cpu_access_dc_datamem_en(
        &mut self,
    ) -> crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set 1 to lock cpu acs mem data mem path configuration"]
    #[inline(always)]
    pub fn cpu_acs_cache_mem_lock(&mut self) -> crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_ACS_CACHE_MEM_CONF_SPEC>>::new(self, 5)
    }
}
#[doc = "`CPU_ACS_CACHE_MEM_CONF` register"]
pub struct CPU_ACS_CACHE_MEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for CPU_ACS_CACHE_MEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
