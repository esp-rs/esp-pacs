#[doc = "Register `ZERO_DET_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ZERO_DET_CLK_CONF` writer"]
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
    #[doc = "Bits 20:21 - Configures the clock source of ZERO DETECT.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn zero_det_func_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable zero_det function clock"]
    #[inline(always)]
    pub fn zero_det_func_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 20:21 - Configures the clock source of ZERO DETECT.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn zero_det_func_clk_sel(&mut self) -> crate::FieldWriter<'_, ZERO_DET_CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, ZERO_DET_CLK_CONF_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable zero_det function clock"]
    #[inline(always)]
    pub fn zero_det_func_clk_en(&mut self) -> crate::BitWriter<'_, ZERO_DET_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ZERO_DET_CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`ZERO_DET_CLK_CONF` register"]
pub struct ZERO_DET_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for ZERO_DET_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
