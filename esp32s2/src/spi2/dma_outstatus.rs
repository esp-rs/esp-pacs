#[doc = "Register `DMA_OUTSTATUS` reader"]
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
    #[doc = "Bits 0:17 - SPI dma out descriptor address."]
    #[inline(always)]
    pub fn dma_outdscr_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:19 - SPI dma out descriptor state."]
    #[inline(always)]
    pub fn dma_outdscr_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:22 - SPI dma out data state."]
    #[inline(always)]
    pub fn dma_out_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:29 - The remains of SPI dma outfifo data."]
    #[inline(always)]
    pub fn dma_outfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x7f) as u8)
    }
    #[doc = "Bit 30 - SPI dma outfifo is full."]
    #[inline(always)]
    pub fn dma_outfifo_full(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - SPI dma outfifo is empty."]
    #[inline(always)]
    pub fn dma_outfifo_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`DMA_OUTSTATUS` register"]
pub struct DMA_OUTSTATUS_SPEC;
unsafe impl crate::RegisterSpec for DMA_OUTSTATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x8000_0000;
}
