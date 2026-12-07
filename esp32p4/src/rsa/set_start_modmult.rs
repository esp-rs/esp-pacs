#[doc = "Register `SET_START_MODMULT` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to start the modular multiplication.\\\\ 0: No effect\\\\ 1: Start\\\\"]
    #[inline(always)]
    pub fn set_start_modmult(&mut self) -> crate::BitWriter<'_, SET_START_MODMULT_SPEC> {
        <crate::BitWriter<'_, SET_START_MODMULT_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_START_MODMULT` register"]
pub struct SET_START_MODMULT_SPEC;
unsafe impl crate::RegisterSpec for SET_START_MODMULT_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
