#[doc = "Register `CACHE_CLK_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_CLK_CONFIG` writer"]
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
    #[doc = "Bit 0 - l2 cahce clk enable"]
    #[inline(always)]
    pub fn reg_l2_cache_clk_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - l1 dcahce clk enable"]
    #[inline(always)]
    pub fn reg_l1_d_cache_clk_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - l1 icahce1 clk enable"]
    #[inline(always)]
    pub fn reg_l1_i1_cache_clk_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - l1 icahce0 clk enable"]
    #[inline(always)]
    pub fn reg_l1_i0_cache_clk_on(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - l2 cahce clk enable"]
    #[inline(always)]
    pub fn reg_l2_cache_clk_on(&mut self) -> crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC> {
        <crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - l1 dcahce clk enable"]
    #[inline(always)]
    pub fn reg_l1_d_cache_clk_on(&mut self) -> crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC> {
        <crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 4 - l1 icahce1 clk enable"]
    #[inline(always)]
    pub fn reg_l1_i1_cache_clk_on(&mut self) -> crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC> {
        <crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - l1 icahce0 clk enable"]
    #[inline(always)]
    pub fn reg_l1_i0_cache_clk_on(&mut self) -> crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC> {
        <crate::BitWriter<'_, CACHE_CLK_CONFIG_SPEC>>::new(self, 5)
    }
}
#[doc = "`CACHE_CLK_CONFIG` register"]
pub struct CACHE_CLK_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for CACHE_CLK_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x33;
}
