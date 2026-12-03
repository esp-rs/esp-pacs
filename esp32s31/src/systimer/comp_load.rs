#[doc = "Register `COMP%s_LOAD` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable COMP0 synchronization, i.e., reload the alarm value/period to COMP0.\\\\ 0: No effect \\\\ 1: Enable COMP0 synchronization\\\\"]
    #[inline(always)]
    pub fn load(&mut self) -> crate::BitWriter<'_, COMP_LOAD_SPEC> {
        <crate::BitWriter<'_, COMP_LOAD_SPEC>>::new(self, 0)
    }
}
#[doc = "`COMP%s_LOAD` register"]
pub struct COMP_LOAD_SPEC;
unsafe impl crate::RegisterSpec for COMP_LOAD_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
