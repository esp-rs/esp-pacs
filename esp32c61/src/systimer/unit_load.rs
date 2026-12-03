#[doc = "Register `UNIT%s_LOAD` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to reload the value of UNIT0, i.e., reloads the values of SYSTIMER_TIMER_UNIT0_VALUE_HI and SYSTIMER_TIMER_UNIT0_VALUE_LO to UNIT0. \\\\ 0: No effect \\\\ 1: Reload the value of UNIT0\\\\"]
    #[inline(always)]
    pub fn load(&mut self) -> crate::BitWriter<'_, UNIT_LOAD_SPEC> {
        <crate::BitWriter<'_, UNIT_LOAD_SPEC>>::new(self, 0)
    }
}
#[doc = "`UNIT%s_LOAD` register"]
pub struct UNIT_LOAD_SPEC;
unsafe impl crate::RegisterSpec for UNIT_LOAD_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
