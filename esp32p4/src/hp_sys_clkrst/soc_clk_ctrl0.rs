#[doc = "Register `SOC_CLK_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SOC_CLK_CTRL0` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn core0_clic_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn core1_clic_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn misc_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn core0_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn core1_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn tcm_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn busmon_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn l1cache_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1cache_d_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i0_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i1_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn trace_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn icm_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn gdma_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn vpu_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn l1cache_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn l1cache_d_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i0_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i1_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn l2cache_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn l2mem_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn l2memmon_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn icm_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn misc_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn trace_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn l2cache_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn l2mem_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn l2memmon_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn tcmmon_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn icm_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn flash_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn psram_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn core0_clic_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn core1_clic_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn misc_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn core0_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn core1_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn tcm_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn busmon_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn l1cache_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1cache_d_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i0_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i1_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn trace_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn icm_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn gdma_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn vpu_cpu_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn l1cache_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn l1cache_d_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i0_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn l1cache_i1_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn l2cache_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn l2mem_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn l2memmon_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn icm_mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn misc_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn trace_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn l2cache_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn l2mem_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn l2memmon_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn tcmmon_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn icm_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn flash_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn psram_sys_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL0_SPEC>>::new(self, 31)
    }
}
#[doc = "`SOC_CLK_CTRL0` register"]
pub struct SOC_CLK_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for SOC_CLK_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xe6df_97af;
}
