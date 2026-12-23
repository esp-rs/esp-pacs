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
#[doc = "Configures to select the clock source of HP_ROOT_CLK.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F160M_CLK\\\\ 2: PLL_F240M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SOC_CLK_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal   = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast = 1,
    #[doc = "2: XTAL_X2_CLK / PLL_F64M_CLK (64 MHz)."]
    XtalX2 = 2,
    #[doc = "3: PLL_F96M_CLK (96 MHz)."]
    Pll    = 3,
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
            1 => SOC_CLK_SEL::RcFast,
            2 => SOC_CLK_SEL::XtalX2,
            3 => SOC_CLK_SEL::Pll,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SOC_CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SOC_CLK_SEL::RcFast
    }
    #[doc = "XTAL_X2_CLK / PLL_F64M_CLK (64 MHz)."]
    #[inline(always)]
    pub fn is_xtal_x2(&self) -> bool {
        *self == SOC_CLK_SEL::XtalX2
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn is_pll(&self) -> bool {
        *self == SOC_CLK_SEL::Pll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SOC_CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::RcFast)
    }
    #[doc = "XTAL_X2_CLK / PLL_F64M_CLK (64 MHz)."]
    #[inline(always)]
    pub fn xtal_x2(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::XtalX2)
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn pll(self) -> &'a mut REG::W {
        self.variant(SOC_CLK_SEL::Pll)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - clk_hproot is div1 of low-speed clock-source if clck-source is a low-speed clock-source such as XTAL/FOSC."]
    #[inline(always)]
    pub fn ls_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - clk_hproot is div3 of SPLL if the clock-source is high-speed clock SPLL."]
    #[inline(always)]
    pub fn hs_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - Configures to select the clock source of HP_ROOT_CLK.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F160M_CLK\\\\ 2: PLL_F240M_CLK\\\\"]
    #[inline(always)]
    pub fn soc_clk_sel(&self) -> crate::FieldReader<SOC_CLK_SEL> {
        <crate::FieldReader<SOC_CLK_SEL>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 24:30 - This field indicates the frequency(MHz) of XTAL."]
    #[inline(always)]
    pub fn clk_xtal_freq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x7f) as u8)
    }
    #[doc = "Bit 31 - This field indicates if cpu debug mode clock is enable. 0: disable, 1: enable(default)."]
    #[inline(always)]
    pub fn cpu_dbgmd_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 16:17 - Configures to select the clock source of HP_ROOT_CLK.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F160M_CLK\\\\ 2: PLL_F240M_CLK\\\\"]
    #[inline(always)]
    pub fn soc_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SYSCLK_CONF_SPEC, 2, SOC_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, SYSCLK_CONF_SPEC, 2, SOC_CLK_SEL, crate::Safe>>::new(self, 16)
    }
    #[doc = "Bit 31 - This field indicates if cpu debug mode clock is enable. 0: disable, 1: enable(default)."]
    #[inline(always)]
    pub fn cpu_dbgmd_clk_en(&mut self) -> crate::BitWriter<'_, SYSCLK_CONF_SPEC> {
        <crate::BitWriter<'_, SYSCLK_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`SYSCLK_CONF` register"]
pub struct SYSCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for SYSCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xa000_0200;
}
