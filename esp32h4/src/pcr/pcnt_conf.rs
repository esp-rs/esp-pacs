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
#[doc = "Configures the clock source of the pcnt.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F32M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F32M_CLK (32 MHz)."]
    PllF32m = 2,
}
impl From<CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SEL {}
impl crate::FieldReader<CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CLK_SEL> {
        match self.bits {
            0 => Some(CLK_SEL::Xtal),
            1 => Some(CLK_SEL::RcFast),
            2 => Some(CLK_SEL::PllF32m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SEL::RcFast
    }
    #[doc = "PLL_F32M_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_pll_f32m(&self) -> bool {
        *self == CLK_SEL::PllF32m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::RcFast)
    }
    #[doc = "PLL_F32M_CLK (32 MHz)."]
    #[inline(always)]
    pub fn pll_f32m(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::PllF32m)
    }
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
    pub fn pcnt_clk_sel(&self) -> crate::FieldReader<CLK_SEL> {
        <crate::FieldReader<CLK_SEL>>::new(((self.bits >> 5) & 3) as u8)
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
    pub fn pcnt_clk_sel(&mut self) -> crate::FieldWriter<'_, PCNT_CONF_SPEC, 2, CLK_SEL> {
        <crate::FieldWriter<'_, PCNT_CONF_SPEC, 2, CLK_SEL>>::new(self, 5)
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
