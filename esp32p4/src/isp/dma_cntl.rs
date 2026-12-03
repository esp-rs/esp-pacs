#[doc = "Register `DMA_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_CNTL` writer"]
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
    #[doc = "Bit 1 - write 1 to update reg_dma_burst_len & reg_dma_data_type"]
    #[inline(always)]
    pub fn dma_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:7 - this field configures the idi data type for image data"]
    #[inline(always)]
    pub fn dma_data_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x3f) as u8)
    }
    #[doc = "Bits 8:19 - this field configures dma burst len when data source is dma. set according to dma_msize, it is the number of 64bits in a dma transfer"]
    #[inline(always)]
    pub fn dma_burst_len(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x0fff) as u16)
    }
    #[doc = "Bits 20:31 - this field configures dma req interval, 12'b1: 1 cycle, 12'b11 2 cycle ..."]
    #[inline(always)]
    pub fn dma_interval(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - write 1 to triger dma to get 1 frame"]
    #[inline(always)]
    pub fn dma_en(&mut self) -> crate::BitWriter<'_, DMA_CNTL_SPEC> {
        <crate::BitWriter<'_, DMA_CNTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - write 1 to update reg_dma_burst_len & reg_dma_data_type"]
    #[inline(always)]
    pub fn dma_update(&mut self) -> crate::BitWriter<'_, DMA_CNTL_SPEC> {
        <crate::BitWriter<'_, DMA_CNTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:7 - this field configures the idi data type for image data"]
    #[inline(always)]
    pub fn dma_data_type(&mut self) -> crate::FieldWriter<'_, DMA_CNTL_SPEC, 6> {
        <crate::FieldWriter<'_, DMA_CNTL_SPEC, 6>>::new(self, 2)
    }
    #[doc = "Bits 8:19 - this field configures dma burst len when data source is dma. set according to dma_msize, it is the number of 64bits in a dma transfer"]
    #[inline(always)]
    pub fn dma_burst_len(&mut self) -> crate::FieldWriter<'_, DMA_CNTL_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DMA_CNTL_SPEC, 12, u16>>::new(self, 8)
    }
    #[doc = "Bits 20:31 - this field configures dma req interval, 12'b1: 1 cycle, 12'b11 2 cycle ..."]
    #[inline(always)]
    pub fn dma_interval(&mut self) -> crate::FieldWriter<'_, DMA_CNTL_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DMA_CNTL_SPEC, 12, u16>>::new(self, 20)
    }
}
#[doc = "`DMA_CNTL` register"]
pub struct DMA_CNTL_SPEC;
unsafe impl crate::RegisterSpec for DMA_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0010_80a8;
}
