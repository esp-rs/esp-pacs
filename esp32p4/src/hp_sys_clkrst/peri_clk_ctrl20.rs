#[doc = "Register `PERI_CLK_CTRL20` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL20` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MCPWM_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F160M_CLK."]
    PllF160m = 2,
}
impl From<MCPWM_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: MCPWM_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MCPWM_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for MCPWM_CLK_SRC {}
impl crate::FieldReader<MCPWM_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MCPWM_CLK_SRC> {
        match self.bits {
            0 => Some(MCPWM_CLK_SRC::Xtal),
            1 => Some(MCPWM_CLK_SRC::RcFast),
            2 => Some(MCPWM_CLK_SRC::PllF160m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == MCPWM_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == MCPWM_CLK_SRC::RcFast
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == MCPWM_CLK_SRC::PllF160m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, MCPWM_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(MCPWM_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(MCPWM_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(MCPWM_CLK_SRC::PllF160m)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TIMG_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F80M_CLK."]
    PllF80m = 2,
}
impl From<TIMG_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: TIMG_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TIMG_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for TIMG_CLK_SRC {}
impl crate::FieldReader<TIMG_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TIMG_CLK_SRC> {
        match self.bits {
            0 => Some(TIMG_CLK_SRC::Xtal),
            1 => Some(TIMG_CLK_SRC::RcFast),
            2 => Some(TIMG_CLK_SRC::PllF80m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == TIMG_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == TIMG_CLK_SRC::RcFast
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == TIMG_CLK_SRC::PllF80m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TIMG_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(TIMG_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(TIMG_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(TIMG_CLK_SRC::PllF80m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn mcpwm0_clk_src_sel(&self) -> crate::FieldReader<MCPWM_CLK_SRC> {
        <crate::FieldReader<MCPWM_CLK_SRC>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn mcpwm0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:10 - Reserved"]
    #[inline(always)]
    pub fn mcpwm0_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
    #[doc = "Bits 11:12 - Reserved"]
    #[inline(always)]
    pub fn mcpwm1_clk_src_sel(&self) -> crate::FieldReader<MCPWM_CLK_SRC> {
        <crate::FieldReader<MCPWM_CLK_SRC>>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn mcpwm1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:21 - Reserved"]
    #[inline(always)]
    pub fn mcpwm1_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bits 22:23 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t0_src_sel(&self) -> crate::FieldReader<TIMG_CLK_SRC> {
        <crate::FieldReader<TIMG_CLK_SRC>>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_src_sel(&self) -> crate::FieldReader<TIMG_CLK_SRC> {
        <crate::FieldReader<TIMG_CLK_SRC>>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:29 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_wdt_src_sel(&self) -> crate::FieldReader<TIMG_CLK_SRC> {
        <crate::FieldReader<TIMG_CLK_SRC>>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_wdt_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_tgrt_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn mcpwm0_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, MCPWM_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, MCPWM_CLK_SRC>>::new(self, 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn mcpwm0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:10 - Reserved"]
    #[inline(always)]
    pub fn mcpwm0_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 8>>::new(self, 3)
    }
    #[doc = "Bits 11:12 - Reserved"]
    #[inline(always)]
    pub fn mcpwm1_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, MCPWM_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, MCPWM_CLK_SRC>>::new(self, 11)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn mcpwm1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:21 - Reserved"]
    #[inline(always)]
    pub fn mcpwm1_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bits 22:23 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t0_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, TIMG_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, TIMG_CLK_SRC>>::new(self, 22)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, TIMG_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, TIMG_CLK_SRC>>::new(self, 25)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:29 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_wdt_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, TIMG_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2, TIMG_CLK_SRC>>::new(self, 28)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_wdt_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_tgrt_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 31)
    }
}
#[doc = "`PERI_CLK_CTRL20` register"]
pub struct PERI_CLK_CTRL20_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL20_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc900_0000;
}
