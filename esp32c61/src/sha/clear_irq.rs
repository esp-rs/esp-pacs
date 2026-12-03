#[doc = "Register `CLEAR_IRQ` writer"]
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
    #[doc = "Bit 0 - Write 1 to clear DMA-SHA interrupt."]
    #[inline(always)]
    pub fn clear_interrupt(&mut self) -> crate::BitWriter<'_, CLEAR_IRQ_SPEC> {
        <crate::BitWriter<'_, CLEAR_IRQ_SPEC>>::new(self, 0)
    }
}
#[doc = "`CLEAR_IRQ` register"]
pub struct CLEAR_IRQ_SPEC;
unsafe impl crate::RegisterSpec for CLEAR_IRQ_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
