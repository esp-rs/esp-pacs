#[doc = "Register `CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLKM_CONF` writer"]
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
    #[doc = "Bits 0:7 - Integral I2S clock divider value."]
    #[inline(always)]
    pub fn clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:13 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn clkm_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:19 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn clkm_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x3f) as u8)
    }
    #[doc = "Bit 20 - Set this bit to enable clock gate."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - Set this bit to select I2S module clock source. 0: No clock. 1: APLL_CLK. 2: PLL_160M_CLK. 3: No clock."]
    #[inline(always)]
    pub fn clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Integral I2S clock divider value."]
    #[inline(always)]
    pub fn clkm_div_num(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:13 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn clkm_div_b(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 6>>::new(self, 8)
    }
    #[doc = "Bits 14:19 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn clkm_div_a(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 6>>::new(self, 14)
    }
    #[doc = "Bit 20 - Set this bit to enable clock gate."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, CLKM_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:22 - Set this bit to select I2S module clock source. 0: No clock. 1: APLL_CLK. 2: PLL_160M_CLK. 3: No clock."]
    #[inline(always)]
    pub fn clk_sel(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 2>>::new(self, 21)
    }
}
#[doc = "`CLKM_CONF` register"]
pub struct CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
