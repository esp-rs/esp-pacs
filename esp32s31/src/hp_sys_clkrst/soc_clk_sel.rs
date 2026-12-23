#[doc = "Register `SOC_CLK_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SOC_CLK_SEL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures to select the clock source of HP_ROOT_CLK.\\\\ 0 (default): XTAL_CLK\\\\ 1: PLL_F300M_CLK\\\\ 2: RC_FAST_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SOC_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: CPLL_CLK."]
    Cpll     = 1,
    #[doc = "2: RC_FAST_CLK."]
    RcFast   = 2,
    #[doc = "3: PLL_F240M_CLK."]
    PllF240m = 3,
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
            1 => SOC_CLK_SEL::Cpll,
            2 => SOC_CLK_SEL::RcFast,
            3 => SOC_CLK_SEL::PllF240m,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SOC_CLK_SEL::Xtal
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn is_cpll(&self) -> bool {
        *self == SOC_CLK_SEL::Cpll
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SOC_CLK_SEL::RcFast
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn is_pll_f240m(&self) -> bool {
        *self == SOC_CLK_SEL::PllF240m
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
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn cpll(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::Cpll)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::RcFast)
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn pll_f240m(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::PllF240m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures to select the clock source of HP_ROOT_CLK.\\\\ 0 (default): XTAL_CLK\\\\ 1: PLL_F300M_CLK\\\\ 2: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn soc_clk_sel(&self) -> crate::FieldReader<SOC_CLK_SEL> {
        <crate::FieldReader<SOC_CLK_SEL>>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures to select the clock source of HP_ROOT_CLK.\\\\ 0 (default): XTAL_CLK\\\\ 1: PLL_F300M_CLK\\\\ 2: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn soc_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SOC_CLK_SEL_SPEC, 2, SOC_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, SOC_CLK_SEL_SPEC, 2, SOC_CLK_SEL, crate::Safe>>::new(self, 0)
    }
}
#[doc = "`SOC_CLK_SEL` register"]
pub struct SOC_CLK_SEL_SPEC;
unsafe impl crate::RegisterSpec for SOC_CLK_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
