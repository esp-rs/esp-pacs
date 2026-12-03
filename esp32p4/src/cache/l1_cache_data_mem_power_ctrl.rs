#[doc = "Register `L1_CACHE_DATA_MEM_POWER_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_DATA_MEM_POWER_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to close clock gating of L1-ICache0 data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l1_icache0_data_mem_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to power L1-ICache0 data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to power L1-ICache0 data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to close clock gating of L1-ICache1 data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l1_icache1_data_mem_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The bit is used to power L1-ICache1 data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The bit is used to power L1-ICache1 data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_data_mem_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_data_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_data_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_data_mem_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_data_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_data_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - The bit is used to close clock gating of L1-DCache data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l1_dcache_data_mem_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - The bit is used to power L1-DCache data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - The bit is used to power L1-DCache data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_force_pu(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The bit is used to close clock gating of L1-ICache0 data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l1_icache0_data_mem_force_on(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to power L1-ICache0 data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_force_pd(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to power L1-ICache0 data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l1_icache0_data_mem_force_pu(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - The bit is used to close clock gating of L1-ICache1 data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l1_icache1_data_mem_force_on(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to power L1-ICache1 data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_force_pd(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The bit is used to power L1-ICache1 data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l1_icache1_data_mem_force_pu(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 16 - The bit is used to close clock gating of L1-DCache data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l1_dcache_data_mem_force_on(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - The bit is used to power L1-DCache data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_force_pd(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - The bit is used to power L1-DCache data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l1_dcache_data_mem_force_pu(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 18)
    }
}
#[doc = "`L1_CACHE_DATA_MEM_POWER_CTRL` register"]
pub struct L1_CACHE_DATA_MEM_POWER_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_DATA_MEM_POWER_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0005_5555;
}
