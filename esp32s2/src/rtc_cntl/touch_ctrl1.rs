#[doc = "Register `TOUCH_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_CTRL1` writer"]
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
    #[doc = "Bits 0:15 - Set sleep cycles for touch timer."]
    #[inline(always)]
    pub fn touch_sleep_cycles(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Configure measurement length (in 8 MHz), i.e., charge/discharge times."]
    #[inline(always)]
    pub fn touch_meas_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Set sleep cycles for touch timer."]
    #[inline(always)]
    pub fn touch_sleep_cycles(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TOUCH_CTRL1_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Configure measurement length (in 8 MHz), i.e., charge/discharge times."]
    #[inline(always)]
    pub fn touch_meas_num(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TOUCH_CTRL1_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`TOUCH_CTRL1` register"]
pub struct TOUCH_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1000_0100;
}
