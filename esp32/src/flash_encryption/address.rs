#[doc = "Register `ADDRESS` writer"]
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
    #[doc = "Bits 0:7 - The physical address on the off-chip flash must be 8-word boundary aligned."]
    #[inline(always)]
    pub fn address(&mut self) -> crate::FieldWriter<'_, ADDRESS_SPEC, 8> {
        <crate::FieldWriter<'_, ADDRESS_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`ADDRESS` register"]
pub struct ADDRESS_SPEC;
unsafe impl crate::RegisterSpec for ADDRESS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
