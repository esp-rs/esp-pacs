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
    pub fn timergrp1_t0_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn systimer_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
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
    pub fn timergrp1_t0_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2>>::new(self, 23)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_t1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:27 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL21_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn timergrp1_wdt_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn systimer_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL21_SPEC>>::new(self, 29)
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
