#[doc = "Register `DEBUG_DMA_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEBUG_DMA_SEL` writer"]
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
    #[doc = "Bits 0:7 - Every bit represents a dma in h264"]
    #[inline(always)]
    pub fn dbg_dma_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Every bit represents a dma in h264"]
    #[inline(always)]
    pub fn dbg_dma_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_DMA_SEL_SPEC, 8> {
        <crate::FieldWriter<'_, DEBUG_DMA_SEL_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`DEBUG_DMA_SEL` register"]
pub struct DEBUG_DMA_SEL_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_DMA_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
