#[doc = "Register `AHB_DMA_IN_INT_RAW_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_IN_INT_RAW_CH%s` writer"]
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
    #[doc = "Bit 0 - The raw interrupt status of AHB_DMA_IN_DONE_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_done_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of AHB_DMA_IN_SUC_EOF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_suc_eof_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The raw interrupt status of AHB_DMA_IN_ERR_EOF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_err_eof_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The raw interrupt status of AHB_DMA_IN_DSCR_ERR_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_err_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The raw interrupt status of AHB_DMA_IN_DSCR_EMPTY_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_empty_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The raw interrupt status of AHB_DMA_INFIFO_OVF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_infifo_ovf_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The raw interrupt status of AHB_DMA_INFIFO_UDF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_infifo_udf_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The raw interrupt status of AHB_DMA_IN_RESP_ERR_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_ahbinf_resp_err_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The raw interrupt status of AHB_DMA_IN_DONE_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_done_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of AHB_DMA_IN_SUC_EOF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_suc_eof_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The raw interrupt status of AHB_DMA_IN_ERR_EOF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_err_eof_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The raw interrupt status of AHB_DMA_IN_DSCR_ERR_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_err_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The raw interrupt status of AHB_DMA_IN_DSCR_EMPTY_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_empty_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The raw interrupt status of AHB_DMA_INFIFO_OVF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_infifo_ovf_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The raw interrupt status of AHB_DMA_INFIFO_UDF_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_infifo_udf_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The raw interrupt status of AHB_DMA_IN_RESP_ERR_CH%s_INT."]
    #[inline(always)]
    pub fn ahb_dma_in_ahbinf_resp_err_ch_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_INT_RAW_CH_SPEC>>::new(self, 7)
    }
}
#[doc = "`AHB_DMA_IN_INT_RAW_CH%s` register"]
pub struct AHB_DMA_IN_INT_RAW_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_IN_INT_RAW_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
