#[doc = "Register `CACHE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_CONF` writer"]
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
    #[doc = "Bit 0 - Set 1 to enable icache0 clock"]
    #[inline(always)]
    pub fn icache0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to enable icache1 clock"]
    #[inline(always)]
    pub fn icache1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to enable dcache clock"]
    #[inline(always)]
    pub fn dcache_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set 1 to reset icache0 module"]
    #[inline(always)]
    pub fn icache0_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set 1 to reset icache1 module"]
    #[inline(always)]
    pub fn icache1_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set 1 to reset dcache module"]
    #[inline(always)]
    pub fn dcache_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Set 1 to reset total cache module"]
    #[inline(always)]
    pub fn cache_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to enable icache0 clock"]
    #[inline(always)]
    pub fn icache0_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to enable icache1 clock"]
    #[inline(always)]
    pub fn icache1_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to enable dcache clock"]
    #[inline(always)]
    pub fn dcache_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set 1 to reset icache0 module"]
    #[inline(always)]
    pub fn icache0_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set 1 to reset icache1 module"]
    #[inline(always)]
    pub fn icache1_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set 1 to reset dcache module"]
    #[inline(always)]
    pub fn dcache_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8 - Set 1 to reset total cache module"]
    #[inline(always)]
    pub fn cache_rst_en(&mut self) -> crate::BitWriter<'_, CACHE_CONF_SPEC> {
        <crate::BitWriter<'_, CACHE_CONF_SPEC>>::new(self, 8)
    }
}
#[doc = "`CACHE_CONF` register"]
pub struct CACHE_CONF_SPEC;
unsafe impl crate::RegisterSpec for CACHE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
