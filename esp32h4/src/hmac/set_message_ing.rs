#[doc = "Register `SET_MESSAGE_ING` writer"]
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
    #[doc = "Bit 0 - Configures whether or not there are unprocessed message blocks. \\\\0: No unprocessed message block \\\\1: There are still some message blocks to be processed."]
    #[inline(always)]
    pub fn set_text_ing(&mut self) -> crate::BitWriter<'_, SET_MESSAGE_ING_SPEC> {
        <crate::BitWriter<'_, SET_MESSAGE_ING_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_MESSAGE_ING` register"]
pub struct SET_MESSAGE_ING_SPEC;
unsafe impl crate::RegisterSpec for SET_MESSAGE_ING_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
