#[doc = "Register `AUTOBAUD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AUTOBAUD` writer"]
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
    #[doc = "Bit 0 - This is the enable bit for baud rate detection."]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 8:15 - When input pulse width is lower than this value, the pulse is ignored. This register is used in autobaud detection."]
    #[inline(always)]
    pub fn glitch_filt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This is the enable bit for baud rate detection."]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, AUTOBAUD_SPEC> {
        <crate::BitWriter<'_, AUTOBAUD_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - When input pulse width is lower than this value, the pulse is ignored. This register is used in autobaud detection."]
    #[inline(always)]
    pub fn glitch_filt(&mut self) -> crate::FieldWriter<'_, AUTOBAUD_SPEC, 8> {
        <crate::FieldWriter<'_, AUTOBAUD_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`AUTOBAUD` register"]
pub struct AUTOBAUD_SPEC;
unsafe impl crate::RegisterSpec for AUTOBAUD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1000;
}
