#[doc = "Register `SET_ME` writer"]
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
    #[doc = "Bit 0 - Write 1 to this register to start DS operation."]
    #[inline(always)]
    pub fn set_me(&mut self) -> crate::BitWriter<'_, SET_ME_SPEC> {
        <crate::BitWriter<'_, SET_ME_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_ME` register"]
pub struct SET_ME_SPEC;
unsafe impl crate::RegisterSpec for SET_ME_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
