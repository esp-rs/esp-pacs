#[doc = "Register `AHB_DMA_OUT_STATE_CH%s` reader"]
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
    #[doc = "Bits 0:17 - Represents the lower 18 bits of the address of the next transmit descriptor to be processed."]
    #[inline(always)]
    pub fn ahb_dma_outlink_dscr_addr_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:19 - reserved"]
    #[inline(always)]
    pub fn ahb_dma_out_dscr_state_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:22 - reserved"]
    #[inline(always)]
    pub fn ahb_dma_out_state_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
}
#[doc = "`AHB_DMA_OUT_STATE_CH%s` register"]
pub struct AHB_DMA_OUT_STATE_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUT_STATE_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
