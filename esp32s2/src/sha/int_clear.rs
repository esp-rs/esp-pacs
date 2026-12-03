#[doc = "Register `INT_CLEAR` writer"]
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
    #[doc = "Bit 0 - Clears DMA-SHA interrupt."]
    #[inline(always)]
    pub fn clear_interrupt(&mut self) -> crate::BitWriter<'_, INT_CLEAR_SPEC> {
        <crate::BitWriter<'_, INT_CLEAR_SPEC>>::new(self, 0)
    }
}
#[doc = "`INT_CLEAR` register"]
pub struct INT_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
