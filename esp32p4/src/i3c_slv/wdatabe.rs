#[doc = "Register `WDATABE` writer"]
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
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn wdatabe(&mut self) -> crate::FieldWriter<'_, WDATABE_SPEC, 8> {
        <crate::FieldWriter<'_, WDATABE_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`WDATABE` register"]
pub struct WDATABE_SPEC;
unsafe impl crate::RegisterSpec for WDATABE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
