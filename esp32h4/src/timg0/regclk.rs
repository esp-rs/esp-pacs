#[doc = "Register `REGCLK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGCLK` writer"]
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
    #[doc = "Bit 28 - Configures whether to enable timer's ETM task and event. \\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn etm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures whether to enable WDT's clock. \\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn wdt_clk_is_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures whether to enable Timer 30's clock.\\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn timer_clk_is_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures whether to enable gate clock signal for registers. \\\\ 0: Force clock on for registers \\\\ 1: Support clock only when registers are read or written to by software. \\\\"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 28 - Configures whether to enable timer's ETM task and event. \\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn etm_en(&mut self) -> crate::BitWriter<'_, REGCLK_SPEC> {
        <crate::BitWriter<'_, REGCLK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether to enable WDT's clock. \\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn wdt_clk_is_active(&mut self) -> crate::BitWriter<'_, REGCLK_SPEC> {
        <crate::BitWriter<'_, REGCLK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether to enable Timer 30's clock.\\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn timer_clk_is_active(&mut self) -> crate::BitWriter<'_, REGCLK_SPEC> {
        <crate::BitWriter<'_, REGCLK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether to enable gate clock signal for registers. \\\\ 0: Force clock on for registers \\\\ 1: Support clock only when registers are read or written to by software. \\\\"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, REGCLK_SPEC> {
        <crate::BitWriter<'_, REGCLK_SPEC>>::new(self, 31)
    }
}
#[doc = "`REGCLK` register"]
pub struct REGCLK_SPEC;
unsafe impl crate::RegisterSpec for REGCLK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7000_0000;
}
