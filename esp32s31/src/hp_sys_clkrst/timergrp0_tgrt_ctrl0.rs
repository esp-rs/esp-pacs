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
#[doc = "need_des\n\nValue on reset: 8"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SRC_SEL {
    #[doc = "0: MPLL_CLK."]
    Mpll     = 0,
    #[doc = "1: BBPLL_CLK."]
    Bbpll    = 1,
    #[doc = "2: CPLL_CLK."]
    Cpll     = 2,
    #[doc = "3: APLL_CLK."]
    Apll     = 3,
    #[doc = "4: AHB_CLK."]
    Ahb      = 4,
    #[doc = "5: APB_CLK."]
    Apb      = 5,
    #[doc = "6: ROM_CLK."]
    Rom      = 6,
    #[doc = "7: RC_FAST_CLK."]
    RcFast   = 7,
    #[doc = "8: RC_SLOW_CLK (reset default)."]
    RcSlow   = 8,
    #[doc = "10: XTAL32K_CLK."]
    Xtal32k  = 10,
    #[doc = "12: XTAL_CLK."]
    Xtal     = 12,
    #[doc = "13: UART0 pad clock."]
    Uart0pad = 13,
    #[doc = "14: HP Core 0 clock."]
    Core0    = 14,
    #[doc = "15: HP Core 1 clock."]
    Core1    = 15,
}
impl From<CLK_SRC_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SRC_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SRC_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SRC_SEL {}
impl crate::FieldReader<CLK_SRC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CLK_SRC_SEL> {
        match self.bits {
            0 => Some(CLK_SRC_SEL::Mpll),
            1 => Some(CLK_SRC_SEL::Bbpll),
            2 => Some(CLK_SRC_SEL::Cpll),
            3 => Some(CLK_SRC_SEL::Apll),
            4 => Some(CLK_SRC_SEL::Ahb),
            5 => Some(CLK_SRC_SEL::Apb),
            6 => Some(CLK_SRC_SEL::Rom),
            7 => Some(CLK_SRC_SEL::RcFast),
            8 => Some(CLK_SRC_SEL::RcSlow),
            10 => Some(CLK_SRC_SEL::Xtal32k),
            12 => Some(CLK_SRC_SEL::Xtal),
            13 => Some(CLK_SRC_SEL::Uart0pad),
            14 => Some(CLK_SRC_SEL::Core0),
            15 => Some(CLK_SRC_SEL::Core1),
            _ => None,
        }
    }
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn is_mpll(&self) -> bool {
        *self == CLK_SRC_SEL::Mpll
    }
    #[doc = "BBPLL_CLK."]
    #[inline(always)]
    pub fn is_bbpll(&self) -> bool {
        *self == CLK_SRC_SEL::Bbpll
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn is_cpll(&self) -> bool {
        *self == CLK_SRC_SEL::Cpll
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == CLK_SRC_SEL::Apll
    }
    #[doc = "AHB_CLK."]
    #[inline(always)]
    pub fn is_ahb(&self) -> bool {
        *self == CLK_SRC_SEL::Ahb
    }
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn is_apb(&self) -> bool {
        *self == CLK_SRC_SEL::Apb
    }
    #[doc = "ROM_CLK."]
    #[inline(always)]
    pub fn is_rom(&self) -> bool {
        *self == CLK_SRC_SEL::Rom
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SRC_SEL::RcFast
    }
    #[doc = "RC_SLOW_CLK (reset default)."]
    #[inline(always)]
    pub fn is_rc_slow(&self) -> bool {
        *self == CLK_SRC_SEL::RcSlow
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn is_xtal32k(&self) -> bool {
        *self == CLK_SRC_SEL::Xtal32k
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SRC_SEL::Xtal
    }
    #[doc = "UART0 pad clock."]
    #[inline(always)]
    pub fn is_uart0pad(&self) -> bool {
        *self == CLK_SRC_SEL::Uart0pad
    }
    #[doc = "HP Core 0 clock."]
    #[inline(always)]
    pub fn is_core0(&self) -> bool {
        *self == CLK_SRC_SEL::Core0
    }
    #[doc = "HP Core 1 clock."]
    #[inline(always)]
    pub fn is_core1(&self) -> bool {
        *self == CLK_SRC_SEL::Core1
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, CLK_SRC_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn mpll(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Mpll)
    }
    #[doc = "BBPLL_CLK."]
    #[inline(always)]
    pub fn bbpll(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Bbpll)
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn cpll(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Cpll)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Apll)
    }
    #[doc = "AHB_CLK."]
    #[inline(always)]
    pub fn ahb(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Ahb)
    }
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn apb(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Apb)
    }
    #[doc = "ROM_CLK."]
    #[inline(always)]
    pub fn rom(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Rom)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::RcFast)
    }
    #[doc = "RC_SLOW_CLK (reset default)."]
    #[inline(always)]
    pub fn rc_slow(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::RcSlow)
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn xtal32k(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Xtal32k)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Xtal)
    }
    #[doc = "UART0 pad clock."]
    #[inline(always)]
    pub fn uart0pad(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Uart0pad)
    }
    #[doc = "HP Core 0 clock."]
    #[inline(always)]
    pub fn core0(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Core0)
    }
    #[doc = "HP Core 1 clock."]
    #[inline(always)]
    pub fn core1(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Core1)
    }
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
    pub fn clk_src_sel(&self) -> crate::FieldReader<CLK_SRC_SEL> {
        <crate::FieldReader<CLK_SRC_SEL>>::new(((self.bits >> 1) & 0x0f) as u8)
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
    pub fn clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC, 4, CLK_SRC_SEL> {
        <crate::FieldWriter<'_, TIMERGRP0_TGRT_CTRL0_SPEC, 4, CLK_SRC_SEL>>::new(self, 1)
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
