#[doc = "Register `CTRL2` writer"]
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
    #[doc = "Bit 31 - The FSM will be reset."]
    #[inline(always)]
    pub fn sync_reset(&mut self) -> crate::BitWriter<'_, CTRL2_SPEC> {
        <crate::BitWriter<'_, CTRL2_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL2` register"]
pub struct CTRL2_SPEC;
unsafe impl crate::RegisterSpec for CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
