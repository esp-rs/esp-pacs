#[doc = "Register `ENABLE_W1TS` writer"]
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
    #[doc = "Bits 0:31 - GPIO output enable set register for GPIO0-31"]
    #[inline(always)]
    pub fn enable_w1ts(&mut self) -> crate::FieldWriter<'_, ENABLE_W1TS_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ENABLE_W1TS_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ENABLE_W1TS` register"]
pub struct ENABLE_W1TS_SPEC;
unsafe impl crate::RegisterSpec for ENABLE_W1TS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
