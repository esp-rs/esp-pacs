#[doc = "Register `CORE_CLK_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_CLK_SEL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LP_PERI_CLK_SRC {
    #[doc = "0: LP_FAST_CLK (LP_DYN_FAST_CLK)."]
    LpFast = 0,
    #[doc = "1: XTAL_D2_CLK."]
    XtalD2 = 1,
    #[doc = "2: PLL_LP_CLK (8 MHz)."]
    LpPll  = 2,
}
impl From<LP_PERI_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: LP_PERI_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LP_PERI_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for LP_PERI_CLK_SRC {}
impl crate::FieldReader<LP_PERI_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LP_PERI_CLK_SRC> {
        match self.bits {
            0 => Some(LP_PERI_CLK_SRC::LpFast),
            1 => Some(LP_PERI_CLK_SRC::XtalD2),
            2 => Some(LP_PERI_CLK_SRC::LpPll),
            _ => None,
        }
    }
    #[doc = "LP_FAST_CLK (LP_DYN_FAST_CLK)."]
    #[inline(always)]
    pub fn is_lp_fast(&self) -> bool {
        *self == LP_PERI_CLK_SRC::LpFast
    }
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn is_xtal_d2(&self) -> bool {
        *self == LP_PERI_CLK_SRC::XtalD2
    }
    #[doc = "PLL_LP_CLK (8 MHz)."]
    #[inline(always)]
    pub fn is_lp_pll(&self) -> bool {
        *self == LP_PERI_CLK_SRC::LpPll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, LP_PERI_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "LP_FAST_CLK (LP_DYN_FAST_CLK)."]
    #[inline(always)]
    pub fn lp_fast(self) -> &'a mut REG::W {
        self.variant(LP_PERI_CLK_SRC::LpFast)
    }
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn xtal_d2(self) -> &'a mut REG::W {
        self.variant(LP_PERI_CLK_SRC::XtalD2)
    }
    #[doc = "PLL_LP_CLK (8 MHz)."]
    #[inline(always)]
    pub fn lp_pll(self) -> &'a mut REG::W {
        self.variant(LP_PERI_CLK_SRC::LpPll)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_rx_clk_sel(&self) -> crate::FieldReader<LP_PERI_CLK_SRC> {
        <crate::FieldReader<LP_PERI_CLK_SRC>>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(&self) -> crate::FieldReader<LP_PERI_CLK_SRC> {
        <crate::FieldReader<LP_PERI_CLK_SRC>>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(&self) -> crate::FieldReader<LP_PERI_CLK_SRC> {
        <crate::FieldReader<LP_PERI_CLK_SRC>>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clk_sel(&mut self) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_rx_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2, LP_PERI_CLK_SRC> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2, LP_PERI_CLK_SRC>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2, LP_PERI_CLK_SRC> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2, LP_PERI_CLK_SRC>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2, LP_PERI_CLK_SRC> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2, LP_PERI_CLK_SRC>>::new(self, 30)
    }
}
#[doc = "`CORE_CLK_SEL` register"]
pub struct CORE_CLK_SEL_SPEC;
unsafe impl crate::RegisterSpec for CORE_CLK_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
