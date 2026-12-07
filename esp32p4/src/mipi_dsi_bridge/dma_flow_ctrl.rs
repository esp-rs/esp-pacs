#[doc = "Register `DMA_FLOW_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_FLOW_CTRL` writer"]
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
    #[doc = "Bit 0 - this bit configures the flow controller, 0: dmac as flow controller, 1:dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn dsi_dma_flow_controller(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 4:7 - this field configures the num of blocks when multi-blk is enable and dmac as flow controller"]
    #[inline(always)]
    pub fn dma_flow_multiblk_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures the flow controller, 0: dmac as flow controller, 1:dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn dsi_dma_flow_controller(&mut self) -> crate::BitWriter<'_, DMA_FLOW_CTRL_SPEC> {
        <crate::BitWriter<'_, DMA_FLOW_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - this field configures the num of blocks when multi-blk is enable and dmac as flow controller"]
    #[inline(always)]
    pub fn dma_flow_multiblk_num(&mut self) -> crate::FieldWriter<'_, DMA_FLOW_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, DMA_FLOW_CTRL_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`DMA_FLOW_CTRL` register"]
pub struct DMA_FLOW_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DMA_FLOW_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x11;
}
