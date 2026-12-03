#[doc = "Register `ANA_PLL_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_PLL_CTRL0` writer"]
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
    pub fn plla_cal_end(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn plla_cal_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn cpu_pll_cal_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn cpu_pll_cal_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn sdio_pll_cal_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn sdio_pll_cal_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn bbpll_cal_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn bbpll_cal_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn mspi_cal_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn mspi_cal_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn pll_cal_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn plla_cal_stop(&mut self) -> crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC> {
        <crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn cpu_pll_cal_stop(&mut self) -> crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC> {
        <crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn sdio_pll_cal_stop(&mut self) -> crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC> {
        <crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn bbpll_cal_stop(&mut self) -> crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC> {
        <crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn mspi_cal_stop(&mut self) -> crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC> {
        <crate::BitWriter<'_, ANA_PLL_CTRL0_SPEC>>::new(self, 9)
    }
}
#[doc = "`ANA_PLL_CTRL0` register"]
pub struct ANA_PLL_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for ANA_PLL_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
