#[doc = "Register `MAIN_OVERFLOW` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn main_timer_alarm_load(&mut self) -> crate::BitWriter<'_, MAIN_OVERFLOW_SPEC> {
        <crate::BitWriter<'_, MAIN_OVERFLOW_SPEC>>::new(self, 31)
    }
}
#[doc = "`MAIN_OVERFLOW` register"]
pub struct MAIN_OVERFLOW_SPEC;
unsafe impl crate::RegisterSpec for MAIN_OVERFLOW_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
