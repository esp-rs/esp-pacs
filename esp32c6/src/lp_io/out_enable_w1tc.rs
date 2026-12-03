#[doc = "Register `OUT_ENABLE_W1TC` writer"]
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
    #[doc = "Bits 0:7 - clear one time output data"]
    #[inline(always)]
    pub fn enable_w1tc(&mut self) -> crate::FieldWriter<'_, OUT_ENABLE_W1TC_SPEC, 8> {
        <crate::FieldWriter<'_, OUT_ENABLE_W1TC_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`OUT_ENABLE_W1TC` register"]
pub struct OUT_ENABLE_W1TC_SPEC;
unsafe impl crate::RegisterSpec for OUT_ENABLE_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
