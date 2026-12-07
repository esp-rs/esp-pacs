#[doc = "Register `FEED` writer"]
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
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn rtc_wdt_feed(&mut self) -> crate::BitWriter<'_, FEED_SPEC> {
        <crate::BitWriter<'_, FEED_SPEC>>::new(self, 31)
    }
}
#[doc = "`FEED` register"]
pub struct FEED_SPEC;
unsafe impl crate::RegisterSpec for FEED_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
