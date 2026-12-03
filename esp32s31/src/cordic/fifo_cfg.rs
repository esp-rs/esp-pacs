#[doc = "Register `FIFO_CFG` writer"]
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
    #[doc = "Bit 0 - infifo_reset_register"]
    #[inline(always)]
    pub fn infifo_reset(&mut self) -> crate::BitWriter<'_, FIFO_CFG_SPEC> {
        <crate::BitWriter<'_, FIFO_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - outfifo_reset_register"]
    #[inline(always)]
    pub fn outfifo_reset(&mut self) -> crate::BitWriter<'_, FIFO_CFG_SPEC> {
        <crate::BitWriter<'_, FIFO_CFG_SPEC>>::new(self, 1)
    }
}
#[doc = "`FIFO_CFG` register"]
pub struct FIFO_CFG_SPEC;
unsafe impl crate::RegisterSpec for FIFO_CFG_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
