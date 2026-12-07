#[doc = "Register `CACHE_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_CTRL0` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn cpu_acache_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn cpu_acache_cpu_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn cpu_acache_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn rom_acache_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn rom_acache_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn rom_acache_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn cpu_cache_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn cpu_cache_cpu_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn cpu_cache_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn mspi_cache_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn mspi_cache_sys_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn mspi_cache_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn dcache_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn dcache_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn icache0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn icache0_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn icache1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn icache1_rst_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn cpu_acache_cpu_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn cpu_acache_cpu_clk_force_on(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn cpu_acache_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn rom_acache_mem_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn rom_acache_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn rom_acache_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn cpu_cache_cpu_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn cpu_cache_cpu_clk_force_on(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn cpu_cache_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn mspi_cache_sys_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn mspi_cache_sys_clk_force_on(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn mspi_cache_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn dcache_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn dcache_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn icache0_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn icache0_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn icache1_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn icache1_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CTRL0_SPEC> {
        <crate::BitWriter<'_, CACHE_CTRL0_SPEC>>::new(self, 17)
    }
}
#[doc = "`CACHE_CTRL0` register"]
pub struct CACHE_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for CACHE_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_5249;
}
