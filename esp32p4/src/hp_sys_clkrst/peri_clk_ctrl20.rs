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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn mcpwm0_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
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
    pub fn mcpwm1_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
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
    pub fn timergrp0_t0_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:29 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_wdt_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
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
    pub fn mcpwm0_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2>>::new(self, 0)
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
    pub fn mcpwm1_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2>>::new(self, 11)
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
    pub fn timergrp0_t0_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_t1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL20_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:29 - Reserved"]
    #[inline(always)]
    pub fn timergrp0_wdt_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL20_SPEC, 2>>::new(self, 28)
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
