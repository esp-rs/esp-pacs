#[doc = "Register `AHB_DMA_OUTFIFO_STATUS_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represents whether L1 TX FIFO is full.\\\\0: Not Full\\\\1: Full\\\\"]
    #[inline(always)]
    pub fn ahb_dma_outfifo_full_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents whether L1 TX FIFO is empty.\\\\0: Not empty\\\\1: Empty\\\\"]
    #[inline(always)]
    pub fn ahb_dma_outfifo_empty_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 8:14 - Represents the number of data bytes in L1 TX FIFO for TX channel %s."]
    #[inline(always)]
    pub fn ahb_dma_outfifo_cnt_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 23 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_remain_under_1b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_remain_under_2b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_remain_under_3b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_remain_under_4b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
#[doc = "`AHB_DMA_OUTFIFO_STATUS_CH%s` register"]
pub struct AHB_DMA_OUTFIFO_STATUS_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUTFIFO_STATUS_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0780_0002;
}
