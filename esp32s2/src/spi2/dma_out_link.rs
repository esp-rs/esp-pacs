#[doc = "Register `DMA_OUT_LINK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_OUT_LINK` writer"]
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
    #[doc = "Bits 0:19 - The address of the first outlink descriptor."]
    #[inline(always)]
    pub fn outlink_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bit 28 - Set the bit to stop to use outlink descriptor."]
    #[inline(always)]
    pub fn outlink_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set the bit to start to use outlink descriptor."]
    #[inline(always)]
    pub fn outlink_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set the bit to mount on new outlink descriptors."]
    #[inline(always)]
    pub fn outlink_restart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - spi dma write data status bit."]
    #[inline(always)]
    pub fn dma_tx_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - The address of the first outlink descriptor."]
    #[inline(always)]
    pub fn outlink_addr(&mut self) -> crate::FieldWriter<'_, DMA_OUT_LINK_SPEC, 20, u32> {
        <crate::FieldWriter<'_, DMA_OUT_LINK_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 28 - Set the bit to stop to use outlink descriptor."]
    #[inline(always)]
    pub fn outlink_stop(&mut self) -> crate::BitWriter<'_, DMA_OUT_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_OUT_LINK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set the bit to start to use outlink descriptor."]
    #[inline(always)]
    pub fn outlink_start(&mut self) -> crate::BitWriter<'_, DMA_OUT_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_OUT_LINK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set the bit to mount on new outlink descriptors."]
    #[inline(always)]
    pub fn outlink_restart(&mut self) -> crate::BitWriter<'_, DMA_OUT_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_OUT_LINK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - spi dma write data status bit."]
    #[inline(always)]
    pub fn dma_tx_ena(&mut self) -> crate::BitWriter<'_, DMA_OUT_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_OUT_LINK_SPEC>>::new(self, 31)
    }
}
#[doc = "`DMA_OUT_LINK` register"]
pub struct DMA_OUT_LINK_SPEC;
unsafe impl crate::RegisterSpec for DMA_OUT_LINK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
