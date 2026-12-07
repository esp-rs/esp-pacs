#[doc = "Register `LOAD` writer"]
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
    #[doc = "Bits 0:31 - Write any value to trigger a timer %s time-base counter reload."]
    #[inline(always)]
    pub fn load(&mut self) -> crate::FieldWriter<'_, LOAD_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LOAD_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LOAD` register"]
pub struct LOAD_SPEC;
unsafe impl crate::RegisterSpec for LOAD_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
