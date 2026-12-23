#[doc = "Register `LPPERI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPPERI` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the source clk of LP I2C. 0: LP_FAST_CLK 1: XTAL_D2_CLK\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LP_PERI_CLK_SEL {
    #[doc = "0: LP_FAST_CLK."]
    LpFast = 0,
    #[doc = "1: XTAL_D2_CLK."]
    XtalD2 = 1,
}
impl From<LP_PERI_CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: LP_PERI_CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<LP_PERI_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> LP_PERI_CLK_SEL {
        match self.bits {
            false => LP_PERI_CLK_SEL::LpFast,
            true => LP_PERI_CLK_SEL::XtalD2,
        }
    }
    #[doc = "LP_FAST_CLK."]
    #[inline(always)]
    pub fn is_lp_fast(&self) -> bool {
        *self == LP_PERI_CLK_SEL::LpFast
    }
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn is_xtal_d2(&self) -> bool {
        *self == LP_PERI_CLK_SEL::XtalD2
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, LP_PERI_CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "LP_FAST_CLK."]
    #[inline(always)]
    pub fn lp_fast(self) -> &'a mut REG::W {
        self.variant(LP_PERI_CLK_SEL::LpFast)
    }
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn xtal_d2(self) -> &'a mut REG::W {
        self.variant(LP_PERI_CLK_SEL::XtalD2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 29 - Configures the source clk of HUK 0: 0: RC_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn huk_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures the source clk of LP I2C. 0: LP_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(&self) -> crate::BitReader<LP_PERI_CLK_SEL> {
        <crate::BitReader<LP_PERI_CLK_SEL>>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures the source clk of LP UART. 0: LP_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(&self) -> crate::BitReader<LP_PERI_CLK_SEL> {
        <crate::BitReader<LP_PERI_CLK_SEL>>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 29 - Configures the source clk of HUK 0: 0: RC_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn huk_clk_sel(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures the source clk of LP I2C. 0: LP_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC, LP_PERI_CLK_SEL> {
        <crate::BitWriter<'_, LPPERI_SPEC, LP_PERI_CLK_SEL>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures the source clk of LP UART. 0: LP_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC, LP_PERI_CLK_SEL> {
        <crate::BitWriter<'_, LPPERI_SPEC, LP_PERI_CLK_SEL>>::new(self, 31)
    }
}
#[doc = "`LPPERI` register"]
pub struct LPPERI_SPEC;
unsafe impl crate::RegisterSpec for LPPERI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000_0000;
}
