#[doc = "Register `FIB_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIB_SEL` writer"]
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
    #[doc = "Bit 0 - Clear this bit to control the clock glitch reset with its software enable. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn glitch_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BROWN_OUT.BROWN_OUT_ANA_RST_EN. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Clear this bit to control the super watchdog reset with SWD_CONF.SWD_BYPASS_RST. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn super_wdt_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Clear this bit to control the clock glitch reset with its software enable. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn glitch_rst(&mut self) -> crate::BitWriter<'_, FIB_SEL_SPEC> {
        <crate::BitWriter<'_, FIB_SEL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BROWN_OUT.BROWN_OUT_ANA_RST_EN. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&mut self) -> crate::BitWriter<'_, FIB_SEL_SPEC> {
        <crate::BitWriter<'_, FIB_SEL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Clear this bit to control the super watchdog reset with SWD_CONF.SWD_BYPASS_RST. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn super_wdt_rst(&mut self) -> crate::BitWriter<'_, FIB_SEL_SPEC> {
        <crate::BitWriter<'_, FIB_SEL_SPEC>>::new(self, 2)
    }
}
#[doc = "`FIB_SEL` register"]
pub struct FIB_SEL_SPEC;
unsafe impl crate::RegisterSpec for FIB_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
