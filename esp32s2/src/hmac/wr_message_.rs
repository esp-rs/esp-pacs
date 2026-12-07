#[doc = "Register `WR_MESSAGE_%s` writer"]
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
    #[doc = "Bits 0:31 - Store the %sth 32-bit of message."]
    #[inline(always)]
    pub fn wdata(&mut self) -> crate::FieldWriter<'_, WR_MESSAGE__SPEC, 32, u32> {
        <crate::FieldWriter<'_, WR_MESSAGE__SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`WR_MESSAGE_%s` register"]
pub struct WR_MESSAGE__SPEC;
unsafe impl crate::RegisterSpec for WR_MESSAGE__SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
