#[doc = "Register `_3_DMA_CONTINUE` writer"]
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
    #[doc = "Bit 0 - Continue dma-sha3."]
    #[inline(always)]
    pub fn _3_dma_continue(&mut self) -> crate::BitWriter<'_, _3_DMA_CONTINUE_SPEC> {
        <crate::BitWriter<'_, _3_DMA_CONTINUE_SPEC>>::new(self, 0)
    }
}
#[doc = "`_3_DMA_CONTINUE` register"]
pub struct _3_DMA_CONTINUE_SPEC;
unsafe impl crate::RegisterSpec for _3_DMA_CONTINUE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
