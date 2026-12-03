#[doc = "Register `TX_RESET` writer"]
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
    #[doc = "Bit 0 - Set this bit to reset tx_fifo under dma_aes working mode."]
    #[inline(always)]
    pub fn tx_reset(&mut self) -> crate::BitWriter<'_, TX_RESET_SPEC> {
        <crate::BitWriter<'_, TX_RESET_SPEC>>::new(self, 0)
    }
}
#[doc = "`TX_RESET` register"]
pub struct TX_RESET_SPEC;
unsafe impl crate::RegisterSpec for TX_RESET_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
