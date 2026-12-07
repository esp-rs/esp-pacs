#[doc = "Register `TXTB4_DATA%s` writer"]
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
    #[doc = "Bits 0:31 - Frame buffer word"]
    #[inline(always)]
    pub fn data(&mut self) -> crate::FieldWriter<'_, TXTB4_DATA_SPEC, 32, u32> {
        <crate::FieldWriter<'_, TXTB4_DATA_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`TXTB4_DATA%s` register"]
pub struct TXTB4_DATA_SPEC;
unsafe impl crate::RegisterSpec for TXTB4_DATA_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
