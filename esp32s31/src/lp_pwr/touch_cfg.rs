#[doc = "Register `TOUCH_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_CFG` writer"]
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
    #[doc = "Bits 0:25 - sleep cycles config for touch"]
    #[inline(always)]
    pub fn touch_sleep_cycles(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bit 26 - 1:enables touch timer wakeup source 0:disables touch timer wakeup source"]
    #[inline(always)]
    pub fn touch_sleep_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - 1: force touch task to done state, turn off touch 0: no effect"]
    #[inline(always)]
    pub fn touch_force_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:25 - sleep cycles config for touch"]
    #[inline(always)]
    pub fn touch_sleep_cycles(&mut self) -> crate::FieldWriter<'_, TOUCH_CFG_SPEC, 26, u32> {
        <crate::FieldWriter<'_, TOUCH_CFG_SPEC, 26, u32>>::new(self, 0)
    }
    #[doc = "Bit 26 - 1:enables touch timer wakeup source 0:disables touch timer wakeup source"]
    #[inline(always)]
    pub fn touch_sleep_timer_en(&mut self) -> crate::BitWriter<'_, TOUCH_CFG_SPEC> {
        <crate::BitWriter<'_, TOUCH_CFG_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - 1: force touch task to done state, turn off touch 0: no effect"]
    #[inline(always)]
    pub fn touch_force_done(&mut self) -> crate::BitWriter<'_, TOUCH_CFG_SPEC> {
        <crate::BitWriter<'_, TOUCH_CFG_SPEC>>::new(self, 27)
    }
}
#[doc = "`TOUCH_CFG` register"]
pub struct TOUCH_CFG_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x64;
}
