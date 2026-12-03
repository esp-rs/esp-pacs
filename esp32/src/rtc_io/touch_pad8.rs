#[doc = "Register `TOUCH_PAD8` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_PAD8` writer"]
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
    #[doc = "Bit 19 - connect the rtc pad input to digital pad input Ó0Ó is availbale"]
    #[inline(always)]
    pub fn to_gpio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - default touch sensor tie option. 0: tie low 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - start touch sensor."]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:25 - touch sensor slope control. 3-bit for each touch panel default 100."]
    #[inline(always)]
    pub fn dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 19 - connect the rtc pad input to digital pad input Ó0Ó is availbale"]
    #[inline(always)]
    pub fn to_gpio(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - default touch sensor tie option. 0: tie low 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - start touch sensor."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:25 - touch sensor slope control. 3-bit for each touch panel default 100."]
    #[inline(always)]
    pub fn dac(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD8_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_PAD8_SPEC, 3>>::new(self, 23)
    }
}
#[doc = "`TOUCH_PAD8` register"]
pub struct TOUCH_PAD8_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_PAD8_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200_0000;
}
