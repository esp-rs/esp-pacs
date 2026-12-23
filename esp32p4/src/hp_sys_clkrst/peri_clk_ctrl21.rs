#[doc = "Register `PERI_CLK_CTRL21` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL21` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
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
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SYSTIMER_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal   = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast = 1,
}
impl From<SYSTIMER_CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: SYSTIMER_CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SYSTIMER_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SYSTIMER_CLK_SRC {
        match self.bits {
            false => SYSTIMER_CLK_SRC::Xtal,
            true => SYSTIMER_CLK_SRC::RcFast,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SYSTIMER_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SYSTIMER_CLK_SRC::RcFast
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SYSTIMER_CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SYSTIMER_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SYSTIMER_CLK_SRC::RcFast)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_tgrt_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:19 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_tgrt_clk_div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bits 20:21 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t0_src_sel(&self) -> crate::FieldReader<TIMG_CLK_SRC> {
        <crate::FieldReader<TIMG_CLK_SRC>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_src_sel(&self) -> crate::FieldReader<TIMG_CLK_SRC> {
        <crate::FieldReader<TIMG_CLK_SRC>>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_src_sel(&self) -> crate::FieldReader<TIMG_CLK_SRC> {
        <crate::FieldReader<TIMG_CLK_SRC>>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn systimer_clk_src_sel(&self) -> crate::BitReader<SYSTIMER_CLK_SRC> {
        <crate::BitReader<SYSTIMER_CLK_SRC>>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn systimer_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_tgrt_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 4> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:19 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_tgrt_clk_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 16, u16>>::new(self, 4)
    }
    #[doc = "Bits 20:21 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t0_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2, TIMG_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2, TIMG_CLK_SRC>>::new(self, 20)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2, TIMG_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2, TIMG_CLK_SRC>>::new(self, 23)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:27 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2, TIMG_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2, TIMG_CLK_SRC>>::new(self, 26)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn systimer_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC, SYSTIMER_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC, SYSTIMER_CLK_SRC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn systimer_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 30)
    }
}
#[doc = "`PERI_CLK_CTRL21` register"]
pub struct PERI_CLK_CTRL21_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL21_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5240_0000;
}
