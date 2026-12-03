#[doc = "Register `TIMERGRP0_TGRT_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMERGRP0_TGRT_CTRL0` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bits 5:20 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC> {
        <crate::BitWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:4 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&mut self) -> crate::FieldWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC, 4>>::new(self, 1)
    }
    #[doc = "Bits 5:20 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&mut self) -> crate::FieldWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC, 16, u16>>::new(self, 5)
    }
}
#[doc = "`TIMERGRP0_TGRT_CTRL0` register"]
pub struct TIMERGRP0_TGRT_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for TIMERGRP0_TGRT_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x11;
}
