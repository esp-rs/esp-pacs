#[doc = "Register `SET_START` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to activate the DS peripheral.\\\\ 0: Invalid\\\\ 1: Activate the DS peripheral\\\\"]
    #[inline(always)]
    pub fn set_start(&mut self) -> crate::BitWriter<'_, SET_START_SPEC> {
        <crate::BitWriter<'_, SET_START_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_START` register"]
pub struct SET_START_SPEC;
unsafe impl crate::RegisterSpec for SET_START_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
