#[doc = "Register `TIMER_INT_CLR` writer"]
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
    #[doc = "Bit 0 - The clear signal for read_done interrupt."]
    #[inline(always)]
    pub fn timer_overflow_int_clr(&mut self) -> crate::BitWriter<'_, TIMER_INT_CLR_SPEC> {
        <crate::BitWriter<'_, TIMER_INT_CLR_SPEC>>::new(self, 0)
    }
}
#[doc = "`TIMER_INT_CLR` register"]
pub struct TIMER_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for TIMER_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
