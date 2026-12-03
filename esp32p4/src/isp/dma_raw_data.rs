#[doc = "Register `DMA_RAW_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_RAW_DATA` writer"]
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
    #[doc = "Bits 0:21 - this field configures the the number of 64bits in a frame"]
    #[inline(always)]
    pub fn dma_raw_num_total(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - this field configures the the number of 64bits in a frame"]
    #[inline(always)]
    pub fn dma_raw_num_total(&mut self) -> crate::FieldWriter<'_, DMA_RAW_DATA_SPEC, 22, u32> {
        <crate::FieldWriter<'_, DMA_RAW_DATA_SPEC, 22, u32>>::new(self, 0)
    }
    #[doc = "Bit 31 - write 1 to update reg_dma_raw_num_total"]
    #[inline(always)]
    pub fn dma_raw_num_total_set(&mut self) -> crate::BitWriter<'_, DMA_RAW_DATA_SPEC> {
        <crate::BitWriter<'_, DMA_RAW_DATA_SPEC>>::new(self, 31)
    }
}
#[doc = "`DMA_RAW_DATA` register"]
pub struct DMA_RAW_DATA_SPEC;
unsafe impl crate::RegisterSpec for DMA_RAW_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
