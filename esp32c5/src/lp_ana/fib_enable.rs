#[doc = "Register `FIB_ENABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIB_ENABLE` writer"]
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
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BOD_MODE1_CNTL. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - Clear a bit to control its voltage glitch detector with the power glitch reset enable. While a bit is set, the hardware keeps the detector enabled."]
    #[inline(always)]
    pub fn pwr_glitch_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BOD_MODE1_CNTL. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&mut self) -> crate::BitWriter<'_, FIB_ENABLE_SPEC> {
        <crate::BitWriter<'_, FIB_ENABLE_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:5 - Clear a bit to control its voltage glitch detector with the power glitch reset enable. While a bit is set, the hardware keeps the detector enabled."]
    #[inline(always)]
    pub fn pwr_glitch_ena(&mut self) -> crate::FieldWriter<'_, FIB_ENABLE_SPEC, 4> {
        <crate::FieldWriter<'_, FIB_ENABLE_SPEC, 4>>::new(self, 2)
    }
}
#[doc = "`FIB_ENABLE` register"]
pub struct FIB_ENABLE_SPEC;
unsafe impl crate::RegisterSpec for FIB_ENABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
