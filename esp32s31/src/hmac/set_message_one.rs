#[doc = "Register `SET_MESSAGE_ONE` writer"]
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
    #[doc = "Bit 0 - Calls SHA to calculate one message block."]
    #[inline(always)]
    pub fn set_text_one(&mut self) -> crate::BitWriter<'_, SET_MESSAGE_ONE_SPEC> {
        <crate::BitWriter<'_, SET_MESSAGE_ONE_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_MESSAGE_ONE` register"]
pub struct SET_MESSAGE_ONE_SPEC;
unsafe impl crate::RegisterSpec for SET_MESSAGE_ONE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
