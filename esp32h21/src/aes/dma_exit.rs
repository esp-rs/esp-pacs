#[doc = "Register `DMA_EXIT` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to exit AES operation. \\\\ 0: No effect\\\\ 1: Exit\\\\ Only valid for DMA-AES operation."]
    #[inline(always)]
    pub fn dma_exit(&mut self) -> crate::BitWriter<'_, DMA_EXIT_SPEC> {
        <crate::BitWriter<'_, DMA_EXIT_SPEC>>::new(self, 0)
    }
}
#[doc = "`DMA_EXIT` register"]
pub struct DMA_EXIT_SPEC;
unsafe impl crate::RegisterSpec for DMA_EXIT_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
