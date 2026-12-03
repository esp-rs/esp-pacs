#[doc = "Register `L2_CACHE_DATA_MEM_POWER_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_CACHE_DATA_MEM_POWER_CTRL` writer"]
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
    #[doc = "Bit 20 - The bit is used to close clock gating of L2-Cache data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l2_cache_data_mem_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - The bit is used to power L2-Cache data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l2_cache_data_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - The bit is used to power L2-Cache data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l2_cache_data_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 20 - The bit is used to close clock gating of L2-Cache data memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn l2_cache_data_mem_force_on(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - The bit is used to power L2-Cache data memory down. 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn l2_cache_data_mem_force_pd(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - The bit is used to power L2-Cache data memory up. 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn l2_cache_data_mem_force_pu(
        &mut self,
    ) -> crate::BitWriter<'_, L2_CACHE_DATA_MEM_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_DATA_MEM_POWER_CTRL_SPEC>>::new(self, 22)
    }
}
#[doc = "`L2_CACHE_DATA_MEM_POWER_CTRL` register"]
pub struct L2_CACHE_DATA_MEM_POWER_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L2_CACHE_DATA_MEM_POWER_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0050_0000;
}
