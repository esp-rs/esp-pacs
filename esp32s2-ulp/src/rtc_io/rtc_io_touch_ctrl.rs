#[doc = "Register `RTC_IO_TOUCH_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_IO_TOUCH_CTRL` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn io_touch_bufsel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn io_touch_bufmode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn io_touch_bufsel(&mut self) -> crate::FieldWriter<'_, RTC_IO_TOUCH_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, RTC_IO_TOUCH_CTRL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn io_touch_bufmode(&mut self) -> crate::BitWriter<'_, RTC_IO_TOUCH_CTRL_SPEC> {
        <crate::BitWriter<'_, RTC_IO_TOUCH_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`RTC_IO_TOUCH_CTRL` register"]
pub struct RTC_IO_TOUCH_CTRL_SPEC;
unsafe impl crate::RegisterSpec for RTC_IO_TOUCH_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
