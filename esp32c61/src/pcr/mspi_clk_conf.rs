#[doc = "Register `MSPI_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MSPI_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source for MSPI.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MSPI_FUNC_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F480M_CLK."]
    PllF480m = 2,
}
impl From<MSPI_FUNC_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: MSPI_FUNC_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MSPI_FUNC_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for MSPI_FUNC_CLK_SEL {}
impl crate::FieldReader<MSPI_FUNC_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MSPI_FUNC_CLK_SEL> {
        match self.bits {
            0 => Some(MSPI_FUNC_CLK_SEL::Xtal),
            1 => Some(MSPI_FUNC_CLK_SEL::RcFast),
            2 => Some(MSPI_FUNC_CLK_SEL::PllF480m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == MSPI_FUNC_CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == MSPI_FUNC_CLK_SEL::RcFast
    }
    #[doc = "PLL_F480M_CLK."]
    #[inline(always)]
    pub fn is_pll_f480m(&self) -> bool {
        *self == MSPI_FUNC_CLK_SEL::PllF480m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, MSPI_FUNC_CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(MSPI_FUNC_CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(MSPI_FUNC_CLK_SEL::RcFast)
    }
    #[doc = "PLL_F480M_CLK."]
    #[inline(always)]
    pub fn pll_f480m(self) -> &'a mut REG::W {
        self.variant(MSPI_FUNC_CLK_SEL::PllF480m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Set as one within (0,1,2) to generate div1(default)/div2/div4 of low-speed clock-source to drive clk_mspi_fast. Only avaiable whe the clck-source is a low-speed clock-source such as XTAL/FOSC."]
    #[inline(always)]
    pub fn mspi_fast_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:9 - Configures the clock source for MSPI.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\"]
    #[inline(always)]
    pub fn mspi_func_clk_sel(&self) -> crate::FieldReader<MSPI_FUNC_CLK_SEL> {
        <crate::FieldReader<MSPI_FUNC_CLK_SEL>>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Set 1 to enable mspi func clock"]
    #[inline(always)]
    pub fn mspi_func_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set 1 to reset axi_clock domain of mspi module"]
    #[inline(always)]
    pub fn mspi_axi_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Set as one within (0,1,2) to generate div1(default)/div2/div4 of low-speed clock-source to drive clk_mspi_fast. Only avaiable whe the clck-source is a low-speed clock-source such as XTAL/FOSC."]
    #[inline(always)]
    pub fn mspi_fast_div_num(&mut self) -> crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:9 - Configures the clock source for MSPI.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\"]
    #[inline(always)]
    pub fn mspi_func_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 2, MSPI_FUNC_CLK_SEL> {
        <crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 2, MSPI_FUNC_CLK_SEL>>::new(self, 8)
    }
    #[doc = "Bit 10 - Set 1 to enable mspi func clock"]
    #[inline(always)]
    pub fn mspi_func_clk_en(&mut self) -> crate::BitWriter<'_, MSPI_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, MSPI_CLK_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set 1 to reset axi_clock domain of mspi module"]
    #[inline(always)]
    pub fn mspi_axi_rst_en(&mut self) -> crate::BitWriter<'_, MSPI_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, MSPI_CLK_CONF_SPEC>>::new(self, 11)
    }
}
#[doc = "`MSPI_CLK_CONF` register"]
pub struct MSPI_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for MSPI_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400;
}
