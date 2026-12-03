#[doc = "Register `AHB_DMA_OUT_PERI_SEL_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_OUT_PERI_SEL_CH%s` writer"]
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
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel %s.\\\\ 0: ADC\\\\ 1: DAC\\\\ 2~15: DUMMY \\\\"]
    #[inline(always)]
    pub fn ahb_dma_peri_out_sel_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel %s.\\\\ 0: ADC\\\\ 1: DAC\\\\ 2~15: DUMMY \\\\"]
    #[inline(always)]
    pub fn ahb_dma_peri_out_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_OUT_PERI_SEL_CH_SPEC, 6> {
        <crate::FieldWriter<'_, AHB_DMA_OUT_PERI_SEL_CH_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`AHB_DMA_OUT_PERI_SEL_CH%s` register"]
pub struct AHB_DMA_OUT_PERI_SEL_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUT_PERI_SEL_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
