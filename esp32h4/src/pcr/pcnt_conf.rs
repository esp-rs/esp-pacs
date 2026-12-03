#[doc = "Register `PCNT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PCNT_CONF` writer"]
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
    #[doc = "Bit 0 - Set 1 to enable pcnt clock"]
    #[inline(always)]
    pub fn pcnt_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to reset pcnt module"]
    #[inline(always)]
    pub fn pcnt_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to enable pcnt reg clock"]
    #[inline(always)]
    pub fn pcnt_reg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set 1 to reset pcnt reg module"]
    #[inline(always)]
    pub fn pcnt_reg_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Query this field after reset pcnt module"]
    #[inline(always)]
    pub fn pcnt_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Configures the clock source of the pcnt.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F32M_CLK\\\\"]
    #[inline(always)]
    pub fn pcnt_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 7:10 - The integral part of the frequency divider factor of the pcnt function clock."]
    #[inline(always)]
    pub fn pcnt_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to enable pcnt clock"]
    #[inline(always)]
    pub fn pcnt_clk_en(&mut self) -> crate::BitWriter<'_, PCNT_CONF_SPEC> {
        <crate::BitWriter<'_, PCNT_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to reset pcnt module"]
    #[inline(always)]
    pub fn pcnt_rst_en(&mut self) -> crate::BitWriter<'_, PCNT_CONF_SPEC> {
        <crate::BitWriter<'_, PCNT_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to enable pcnt reg clock"]
    #[inline(always)]
    pub fn pcnt_reg_clk_en(&mut self) -> crate::BitWriter<'_, PCNT_CONF_SPEC> {
        <crate::BitWriter<'_, PCNT_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set 1 to reset pcnt reg module"]
    #[inline(always)]
    pub fn pcnt_reg_rst_en(&mut self) -> crate::BitWriter<'_, PCNT_CONF_SPEC> {
        <crate::BitWriter<'_, PCNT_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 5:6 - Configures the clock source of the pcnt.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F32M_CLK\\\\"]
    #[inline(always)]
    pub fn pcnt_clk_sel(&mut self) -> crate::FieldWriter<'_, PCNT_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, PCNT_CONF_SPEC, 2>>::new(self, 5)
    }
    #[doc = "Bits 7:10 - The integral part of the frequency divider factor of the pcnt function clock."]
    #[inline(always)]
    pub fn pcnt_clk_div_num(&mut self) -> crate::FieldWriter<'_, PCNT_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, PCNT_CONF_SPEC, 4>>::new(self, 7)
    }
}
#[doc = "`PCNT_CONF` register"]
pub struct PCNT_CONF_SPEC;
unsafe impl crate::RegisterSpec for PCNT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x10;
}
