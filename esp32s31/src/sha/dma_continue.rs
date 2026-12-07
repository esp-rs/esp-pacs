#[doc = "Register `DMA_CONTINUE` writer"]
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
    #[doc = "Bit 0 - Write 1 to continue DMA-SHA calculation."]
    #[inline(always)]
    pub fn dma_continue(&mut self) -> crate::BitWriter<'_, DMA_CONTINUE_SPEC> {
        <crate::BitWriter<'_, DMA_CONTINUE_SPEC>>::new(self, 0)
    }
}
#[doc = "`DMA_CONTINUE` register"]
pub struct DMA_CONTINUE_SPEC;
unsafe impl crate::RegisterSpec for DMA_CONTINUE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
