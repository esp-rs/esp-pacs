#[doc = "Register `SPI_DMA_CHAN_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_DMA_CHAN_SEL` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn spi1_dma_chan_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn spi2_dma_chan_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn spi3_dma_chan_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn spi1_dma_chan_sel(&mut self) -> crate::FieldWriter<'_, SPI_DMA_CHAN_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_DMA_CHAN_SEL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn spi2_dma_chan_sel(&mut self) -> crate::FieldWriter<'_, SPI_DMA_CHAN_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_DMA_CHAN_SEL_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn spi3_dma_chan_sel(&mut self) -> crate::FieldWriter<'_, SPI_DMA_CHAN_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_DMA_CHAN_SEL_SPEC, 2>>::new(self, 4)
    }
}
#[doc = "`SPI_DMA_CHAN_SEL` register"]
pub struct SPI_DMA_CHAN_SEL_SPEC;
unsafe impl crate::RegisterSpec for SPI_DMA_CHAN_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
