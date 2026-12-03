#[doc = "Register `IV_%s` writer"]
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
    #[doc = "Bits 0:31 - IV block data."]
    #[inline(always)]
    pub fn iv(&mut self) -> crate::FieldWriter<'_, IV__SPEC, 32, u32> {
        <crate::FieldWriter<'_, IV__SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`IV_%s` register"]
pub struct IV__SPEC;
unsafe impl crate::RegisterSpec for IV__SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
