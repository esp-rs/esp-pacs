#[doc = "Register `SYSCLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYSCLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This field is used to select SOC clock.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SOC_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal   = 0,
    #[doc = "1: PLL_CLK."]
    Pll    = 1,
    #[doc = "2: RC_FAST_CLK."]
    RcFast = 2,
    #[doc = "3: APLL_CLK."]
    Apll   = 3,
}
impl From<SOC_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SOC_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SOC_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SOC_CLK_SEL {}
impl crate::FieldReader<SOC_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SOC_CLK_SEL {
        match self.bits {
            0 => SOC_CLK_SEL::Xtal,
            1 => SOC_CLK_SEL::Pll,
            2 => SOC_CLK_SEL::RcFast,
            3 => SOC_CLK_SEL::Apll,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SOC_CLK_SEL::Xtal
    }
    #[doc = "PLL_CLK."]
    #[inline(always)]
    pub fn is_pll(&self) -> bool {
        *self == SOC_CLK_SEL::Pll
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SOC_CLK_SEL::RcFast
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == SOC_CLK_SEL::Apll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SOC_CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::Xtal)
    }
    #[doc = "PLL_CLK."]
    #[inline(always)]
    pub fn pll(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::Pll)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::RcFast)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::Apll)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:9 - This field is used to set the count of prescaler of XTAL\\_CLK."]
    #[inline(always)]
    pub fn pre_div_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:11 - This field is used to select SOC clock."]
    #[inline(always)]
    pub fn soc_clk_sel(&self) -> crate::FieldReader<SOC_CLK_SEL> {
        <crate::FieldReader<SOC_CLK_SEL>>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:18 - This field is used to read XTAL frequency in MHz."]
    #[inline(always)]
    pub fn clk_xtal_freq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x7f) as u8)
    }
    #[doc = "Bit 19 - Not used, extends from ESP32."]
    #[inline(always)]
    pub fn clk_div_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - This field is used to set the count of prescaler of XTAL\\_CLK."]
    #[inline(always)]
    pub fn pre_div_cnt(&mut self) -> crate::FieldWriter<'_, SYSCLK_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SYSCLK_CONF_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:11 - This field is used to select SOC clock."]
    #[inline(always)]
    pub fn soc_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SYSCLK_CONF_SPEC, 2, SOC_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, SYSCLK_CONF_SPEC, 2, SOC_CLK_SEL, crate::Safe>>::new(self, 10)
    }
}
#[doc = "`SYSCLK_CONF` register"]
pub struct SYSCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for SYSCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
