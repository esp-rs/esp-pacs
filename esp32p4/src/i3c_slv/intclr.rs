#[doc = "Register `INTCLR` writer"]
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
    #[doc = "Bit 10 - Interrupt on STOP state on the bus. See Start as the preferred interrupt when needed. This interrupt may not trigger for quick STOP/START combination, as it relates to the state of being stopped."]
    #[inline(always)]
    pub fn stop_clr(&mut self) -> crate::BitWriter<'_, INTCLR_SPEC> {
        <crate::BitWriter<'_, INTCLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Interrupt when receiving a message from Master, which is not being handled by the block (excludes CCCs being handled automatically). If FIFO, then RX fullness trigger. If DMA, then message end."]
    #[inline(always)]
    pub fn rxpend_clr(&mut self) -> crate::BitWriter<'_, INTCLR_SPEC> {
        <crate::BitWriter<'_, INTCLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn txsend_clr(&mut self) -> crate::BitWriter<'_, INTCLR_SPEC> {
        <crate::BitWriter<'_, INTCLR_SPEC>>::new(self, 12)
    }
}
#[doc = "`INTCLR` register"]
pub struct INTCLR_SPEC;
unsafe impl crate::RegisterSpec for INTCLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
