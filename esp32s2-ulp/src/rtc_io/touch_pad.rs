#[doc = "Register `TOUCH_PAD%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_PAD%s` writer"]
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
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Output enable in sleep mode."]
    #[inline(always)]
    pub fn slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Input enable in sleep mode."]
    #[inline(always)]
    pub fn slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 0: no sleep mode. 1: enable sleep mode."]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Connect the RTC pad input to digital pad input. 0 is available."]
    #[inline(always)]
    pub fn mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - The tie option of touch sensor. 0: tie low. 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Start touch sensor."]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:25 - Touch sensor slope control. 3-bit for each touch pad, defaults to 0x4."]
    #[inline(always)]
    pub fn dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Output enable in sleep mode."]
    #[inline(always)]
    pub fn slp_oe(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Input enable in sleep mode."]
    #[inline(always)]
    pub fn slp_ie(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 0: no sleep mode. 1: enable sleep mode."]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn fun_sel(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - Connect the RTC pad input to digital pad input. 0 is available."]
    #[inline(always)]
    pub fn mux_sel(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - The tie option of touch sensor. 0: tie low. 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Start touch sensor."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:25 - Touch sensor slope control. 3-bit for each touch pad, defaults to 0x4."]
    #[inline(always)]
    pub fn dac(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_PAD_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn rue(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn rde(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn drv(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2>>::new(self, 29)
    }
}
#[doc = "`TOUCH_PAD%s` register"]
pub struct TOUCH_PAD_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_PAD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5200_0000;
}
