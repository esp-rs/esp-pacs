#[doc = "Register `TOUCH_TIMEOUT_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_TIMEOUT_CTRL` writer"]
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
    #[doc = "Bits 0:21 - configure touch timerout time"]
    #[inline(always)]
    pub fn touch_timeout_num(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bit 22 - enable touch timerout"]
    #[inline(always)]
    pub fn touch_timeout_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - configure touch timerout time"]
    #[inline(always)]
    pub fn touch_timeout_num(
        &mut self,
    ) -> crate::FieldWriter<'_, TOUCH_TIMEOUT_CTRL_SPEC, 22, u32> {
        <crate::FieldWriter<'_, TOUCH_TIMEOUT_CTRL_SPEC, 22, u32>>::new(self, 0)
    }
    #[doc = "Bit 22 - enable touch timerout"]
    #[inline(always)]
    pub fn touch_timeout_en(&mut self) -> crate::BitWriter<'_, TOUCH_TIMEOUT_CTRL_SPEC> {
        <crate::BitWriter<'_, TOUCH_TIMEOUT_CTRL_SPEC>>::new(self, 22)
    }
}
#[doc = "`TOUCH_TIMEOUT_CTRL` register"]
pub struct TOUCH_TIMEOUT_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_TIMEOUT_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x007f_ffff;
}
