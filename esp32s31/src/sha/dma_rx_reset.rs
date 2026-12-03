#[doc = "Register `DMA_RX_RESET` writer"]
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
    #[doc = "Bit 0 - Write 1 to reset DMA RX FIFO"]
    #[inline(always)]
    pub fn dma_rx_reset(&mut self) -> crate::BitWriter<'_, DMA_RX_RESET_SPEC> {
        <crate::BitWriter<'_, DMA_RX_RESET_SPEC>>::new(self, 0)
    }
}
#[doc = "`DMA_RX_RESET` register"]
pub struct DMA_RX_RESET_SPEC;
unsafe impl crate::RegisterSpec for DMA_RX_RESET_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
