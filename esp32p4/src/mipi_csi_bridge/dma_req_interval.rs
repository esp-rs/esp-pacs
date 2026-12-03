#[doc = "Register `DMA_REQ_INTERVAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_REQ_INTERVAL` writer"]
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
    #[doc = "Bits 0:15 - 16'b1: 1 cycle. 16'b11: 2 cycle. ... ... 16'hFFFF: 16 cycle."]
    #[inline(always)]
    pub fn dma_req_interval(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - 16'b1: 1 cycle. 16'b11: 2 cycle. ... ... 16'hFFFF: 16 cycle."]
    #[inline(always)]
    pub fn dma_req_interval(&mut self) -> crate::FieldWriter<'_, DMA_REQ_INTERVAL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DMA_REQ_INTERVAL_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`DMA_REQ_INTERVAL` register"]
pub struct DMA_REQ_INTERVAL_SPEC;
unsafe impl crate::RegisterSpec for DMA_REQ_INTERVAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
