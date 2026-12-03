#[doc = "Register `LOAD` writer"]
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
    #[doc = "Bit 31 - Set this bit to 1, the value stored in SYSTIMER_TIMER_LOAD_HI and in SYSTIMER_TIMER_LOAD_LO will be loaded to system timer"]
    #[inline(always)]
    pub fn load(&mut self) -> crate::BitWriter<'_, LOAD_SPEC> {
        <crate::BitWriter<'_, LOAD_SPEC>>::new(self, 31)
    }
}
#[doc = "`LOAD` register"]
pub struct LOAD_SPEC;
unsafe impl crate::RegisterSpec for LOAD_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
