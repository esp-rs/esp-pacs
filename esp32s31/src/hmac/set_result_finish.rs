#[doc = "Register `SET_RESULT_FINISH` writer"]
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
    #[doc = "Bit 0 - Configures whether to exit upstream mode and clear calculation results. \\\\0: Not exit \\\\1: Exit upstream mode and clear calculation results."]
    #[inline(always)]
    pub fn set_result_end(&mut self) -> crate::BitWriter<'_, SET_RESULT_FINISH_SPEC> {
        <crate::BitWriter<'_, SET_RESULT_FINISH_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_RESULT_FINISH` register"]
pub struct SET_RESULT_FINISH_SPEC;
unsafe impl crate::RegisterSpec for SET_RESULT_FINISH_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
