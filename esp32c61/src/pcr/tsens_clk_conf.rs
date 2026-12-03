#[doc = "Register `TSENS_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TSENS_CLK_CONF` writer"]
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
    #[doc = "Bit 20 - Configures the clock source of the temperature sensor.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn tsens_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22 - Set 1 to enable tsens clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set 1 to reset tsens module"]
    #[inline(always)]
    pub fn tsens_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 20 - Configures the clock source of the temperature sensor.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn tsens_clk_sel(&mut self) -> crate::BitWriter<'_, TSENS_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, TSENS_CLK_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable tsens clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&mut self) -> crate::BitWriter<'_, TSENS_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, TSENS_CLK_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Set 1 to reset tsens module"]
    #[inline(always)]
    pub fn tsens_rst_en(&mut self) -> crate::BitWriter<'_, TSENS_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, TSENS_CLK_CONF_SPEC>>::new(self, 23)
    }
}
#[doc = "`TSENS_CLK_CONF` register"]
pub struct TSENS_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for TSENS_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
