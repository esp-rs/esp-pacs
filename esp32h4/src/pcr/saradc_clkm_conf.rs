#[doc = "Register `SARADC_CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SARADC_CLKM_CONF` writer"]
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
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bit 20 - Configures the clock source of SAR ADC.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn saradc_clkm_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22 - Set 1 to enable saradc function clock"]
    #[inline(always)]
    pub fn saradc_clkm_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_a(&mut self) -> crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_b(&mut self) -> crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_num(&mut self) -> crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bit 20 - Configures the clock source of SAR ADC.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn saradc_clkm_sel(&mut self) -> crate::BitWriter<'_, SARADC_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, SARADC_CLKM_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable saradc function clock"]
    #[inline(always)]
    pub fn saradc_clkm_en(&mut self) -> crate::BitWriter<'_, SARADC_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, SARADC_CLKM_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`SARADC_CLKM_CONF` register"]
pub struct SARADC_CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for SARADC_CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
