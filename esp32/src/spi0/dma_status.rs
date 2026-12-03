#[doc = "Register `DMA_STATUS` reader"]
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
    #[doc = "Bit 0 - spi dma read data status bit."]
    #[inline(always)]
    pub fn dma_rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - spi dma write data status bit."]
    #[inline(always)]
    pub fn dma_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`DMA_STATUS` register"]
pub struct DMA_STATUS_SPEC;
unsafe impl crate::RegisterSpec for DMA_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
