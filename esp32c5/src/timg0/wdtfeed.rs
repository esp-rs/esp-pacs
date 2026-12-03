#[doc = "Register `WDTFEED` writer"]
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
    #[doc = "Bits 0:31 - Write any value to feed the MWDT. Valid only when write protection is disabled."]
    #[inline(always)]
    pub fn wdt_feed(&mut self) -> crate::FieldWriter<'_, WDTFEED_SPEC, 32, u32> {
        <crate::FieldWriter<'_, WDTFEED_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`WDTFEED` register"]
pub struct WDTFEED_SPEC;
unsafe impl crate::RegisterSpec for WDTFEED_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
