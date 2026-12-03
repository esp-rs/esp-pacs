#[doc = "Register `DMA_CONF` writer"]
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
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn rx_afifo_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn buf_afifo_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 30)
    }
}
#[doc = "`DMA_CONF` register"]
pub struct DMA_CONF_SPEC;
unsafe impl crate::RegisterSpec for DMA_CONF_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
