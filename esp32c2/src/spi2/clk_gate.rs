#[doc = "Register `CLK_GATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_GATE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This bit is used to select SPI module clock source in master mode. 1: PLL_CLK_80M. 0: XTAL CLK.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MST_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: PLL_F40M_CLK (TRM Table 6.2-3, ESP-IDF, esp-hal; Register 20.13 misprints PLL_F80M_CLK)."]
    PllF40m = 1,
}
impl From<MST_CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: MST_CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MST_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MST_CLK_SEL {
        match self.bits {
            false => MST_CLK_SEL::Xtal,
            true => MST_CLK_SEL::PllF40m,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == MST_CLK_SEL::Xtal
    }
    #[doc = "PLL_F40M_CLK (TRM Table 6.2-3, ESP-IDF, esp-hal; Register 20.13 misprints PLL_F80M_CLK)."]
    #[inline(always)]
    pub fn is_pll_f40m(&self) -> bool {
        *self == MST_CLK_SEL::PllF40m
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MST_CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(MST_CLK_SEL::Xtal)
    }
    #[doc = "PLL_F40M_CLK (TRM Table 6.2-3, ESP-IDF, esp-hal; Register 20.13 misprints PLL_F80M_CLK)."]
    #[inline(always)]
    pub fn pll_f40m(self) -> &'a mut REG::W {
        self.variant(MST_CLK_SEL::PllF40m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to enable clk gate"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to power on the SPI module clock."]
    #[inline(always)]
    pub fn mst_clk_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This bit is used to select SPI module clock source in master mode. 1: PLL_CLK_80M. 0: XTAL CLK."]
    #[inline(always)]
    pub fn mst_clk_sel(&self) -> crate::BitReader<MST_CLK_SEL> {
        <crate::BitReader<MST_CLK_SEL>>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable clk gate"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CLK_GATE_SPEC> {
        <crate::BitWriter<'_, CLK_GATE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to power on the SPI module clock."]
    #[inline(always)]
    pub fn mst_clk_active(&mut self) -> crate::BitWriter<'_, CLK_GATE_SPEC> {
        <crate::BitWriter<'_, CLK_GATE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - This bit is used to select SPI module clock source in master mode. 1: PLL_CLK_80M. 0: XTAL CLK."]
    #[inline(always)]
    pub fn mst_clk_sel(&mut self) -> crate::BitWriter<'_, CLK_GATE_SPEC, MST_CLK_SEL> {
        <crate::BitWriter<'_, CLK_GATE_SPEC, MST_CLK_SEL>>::new(self, 2)
    }
}
#[doc = "`CLK_GATE` register"]
pub struct CLK_GATE_SPEC;
unsafe impl crate::RegisterSpec for CLK_GATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
