#[doc = "Register `CONTINUE` writer"]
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
    #[doc = "Bit 0 - Set this bit to 1 to continue AES operation."]
    #[inline(always)]
    pub fn continue_(&mut self) -> crate::BitWriter<'_, CONTINUE_SPEC> {
        <crate::BitWriter<'_, CONTINUE_SPEC>>::new(self, 0)
    }
}
#[doc = "`CONTINUE` register"]
pub struct CONTINUE_SPEC;
unsafe impl crate::RegisterSpec for CONTINUE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
