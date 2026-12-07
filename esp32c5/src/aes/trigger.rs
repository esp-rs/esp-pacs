#[doc = "Register `TRIGGER` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to start AES operation. \\\\ 0: No effect\\\\ 1: Start\\\\"]
    #[inline(always)]
    pub fn trigger(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 0)
    }
}
#[doc = "`TRIGGER` register"]
pub struct TRIGGER_SPEC;
unsafe impl crate::RegisterSpec for TRIGGER_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
