#[doc = "Register `CHNL0_FIFO_CTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit to reset outfifo."]
    #[inline(always)]
    pub fn chnl0_infifo_reset(&mut self) -> crate::BitWriter<'_, CHNL0_FIFO_CTRL_SPEC> {
        <crate::BitWriter<'_, CHNL0_FIFO_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset infifo."]
    #[inline(always)]
    pub fn chnl0_outfifo_reset(&mut self) -> crate::BitWriter<'_, CHNL0_FIFO_CTRL_SPEC> {
        <crate::BitWriter<'_, CHNL0_FIFO_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`CHNL0_FIFO_CTRL` register"]
pub struct CHNL0_FIFO_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CHNL0_FIFO_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
