#[doc = "Register `DMA_BLOCK_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_BLOCK_NUM` writer"]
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
    #[doc = "Bits 0:15 - Configures the DMA-SHA block number."]
    #[inline(always)]
    pub fn dma_block_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures the DMA-SHA block number."]
    #[inline(always)]
    pub fn dma_block_num(&mut self) -> crate::FieldWriter<'_, DMA_BLOCK_NUM_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DMA_BLOCK_NUM_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`DMA_BLOCK_NUM` register"]
pub struct DMA_BLOCK_NUM_SPEC;
unsafe impl crate::RegisterSpec for DMA_BLOCK_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
