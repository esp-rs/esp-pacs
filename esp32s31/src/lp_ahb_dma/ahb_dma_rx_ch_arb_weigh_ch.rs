#[doc = "Register `AHB_DMA_RX_CH_ARB_WEIGH_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_RX_CH_ARB_WEIGH_CH%s` writer"]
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
    #[doc = "Bits 0:3 - Configures the weight(i.e the number of tokens) of RX channel%s"]
    #[inline(always)]
    pub fn ahb_dma_rx_ch_arb_weigh_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures the weight(i.e the number of tokens) of RX channel%s"]
    #[inline(always)]
    pub fn ahb_dma_rx_ch_arb_weigh_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_RX_CH_ARB_WEIGH_CH_SPEC, 4> {
        <crate::FieldWriter<'_, AHB_DMA_RX_CH_ARB_WEIGH_CH_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`AHB_DMA_RX_CH_ARB_WEIGH_CH%s` register"]
pub struct AHB_DMA_RX_CH_ARB_WEIGH_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_RX_CH_ARB_WEIGH_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
