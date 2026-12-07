#[doc = "Register `AHB_DMA_IN_POP_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_IN_POP_CH%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:11 - Represents the data popped from AHB_DMA FIFO."]
    #[inline(always)]
    pub fn ahb_dma_infifo_rdata_ch(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 12 - Configures whether to pop data from AHB_DMA FIFO.\\\\0: Invalid. No effect\\\\1: Pop\\\\"]
    #[inline(always)]
    pub fn ahb_dma_infifo_pop_ch(&mut self) -> crate::BitWriter<'_, AHB_DMA_IN_POP_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_POP_CH_SPEC>>::new(self, 12)
    }
}
#[doc = "`AHB_DMA_IN_POP_CH%s` register"]
pub struct AHB_DMA_IN_POP_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_IN_POP_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0800;
}
