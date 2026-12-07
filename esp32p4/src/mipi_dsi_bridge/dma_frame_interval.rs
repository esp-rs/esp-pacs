#[doc = "Register `DMA_FRAME_INTERVAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_FRAME_INTERVAL` writer"]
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
    #[doc = "Bits 0:9 - this field configures the max frame_slot_cnt"]
    #[inline(always)]
    pub fn dma_frame_slot(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:27 - this field configures the max frame_interval_cnt, frame_interval_cnt increased by 1 when frame_slot_cnt if full"]
    #[inline(always)]
    pub fn dma_frame_interval(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 10) & 0x0003_ffff)
    }
    #[doc = "Bit 28 - this bit configures enable multi-blk transfer, 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dma_multiblk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - this bit configures enable interval between frame transfer, 0: disable, 1: enable"]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - this field configures the max frame_slot_cnt"]
    #[inline(always)]
    pub fn dma_frame_slot(&mut self) -> crate::FieldWriter<'_, DMA_FRAME_INTERVAL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, DMA_FRAME_INTERVAL_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:27 - this field configures the max frame_interval_cnt, frame_interval_cnt increased by 1 when frame_slot_cnt if full"]
    #[inline(always)]
    pub fn dma_frame_interval(
        &mut self,
    ) -> crate::FieldWriter<'_, DMA_FRAME_INTERVAL_SPEC, 18, u32> {
        <crate::FieldWriter<'_, DMA_FRAME_INTERVAL_SPEC, 18, u32>>::new(self, 10)
    }
    #[doc = "Bit 28 - this bit configures enable multi-blk transfer, 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dma_multiblk_en(&mut self) -> crate::BitWriter<'_, DMA_FRAME_INTERVAL_SPEC> {
        <crate::BitWriter<'_, DMA_FRAME_INTERVAL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - this bit configures enable interval between frame transfer, 0: disable, 1: enable"]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, DMA_FRAME_INTERVAL_SPEC> {
        <crate::BitWriter<'_, DMA_FRAME_INTERVAL_SPEC>>::new(self, 29)
    }
}
#[doc = "`DMA_FRAME_INTERVAL` register"]
pub struct DMA_FRAME_INTERVAL_SPEC;
unsafe impl crate::RegisterSpec for DMA_FRAME_INTERVAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000_2409;
}
