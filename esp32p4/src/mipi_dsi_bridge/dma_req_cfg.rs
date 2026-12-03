#[doc = "Register `DMA_REQ_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_REQ_CFG` writer"]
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
    #[doc = "Bits 0:11 - this field configures the num of 64-bit in one dma burst transfer, valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn dma_burst_len(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - this field configures the num of 64-bit in one dma burst transfer, valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn dma_burst_len(&mut self) -> crate::FieldWriter<'_, DMA_REQ_CFG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DMA_REQ_CFG_SPEC, 12, u16>>::new(self, 0)
    }
}
#[doc = "`DMA_REQ_CFG` register"]
pub struct DMA_REQ_CFG_SPEC;
unsafe impl crate::RegisterSpec for DMA_REQ_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x80;
}
