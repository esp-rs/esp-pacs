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
    #[doc = "Bit 31 - Configure this bit to feed the RWDT.\\\\ 0: Invalid\\\\ 1: Feed RWDT"]
    #[inline(always)]
    pub fn wdt_feed(&mut self) -> crate::BitWriter<'_, WDTFEED_SPEC> {
        <crate::BitWriter<'_, WDTFEED_SPEC>>::new(self, 31)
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
