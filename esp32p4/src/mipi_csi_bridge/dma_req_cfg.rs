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
    #[doc = "Bits 0:11 - DMA burst length."]
    #[inline(always)]
    pub fn dma_burst_len(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12 - 1: reg_dma_burst_len & reg_dma_burst_len will be updated by dma block finish. 0: updated by frame."]
    #[inline(always)]
    pub fn dma_cfg_upd_by_blk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: mask dma request when reading frame info. 0: disable mask."]
    #[inline(always)]
    pub fn dma_force_rd_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - 0: dma as flow controller. 1: csi_bridge as flow controller"]
    #[inline(always)]
    pub fn csi_dma_flow_controller(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - DMA burst length."]
    #[inline(always)]
    pub fn dma_burst_len(&mut self) -> crate::FieldWriter<'_, DMA_REQ_CFG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DMA_REQ_CFG_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bit 12 - 1: reg_dma_burst_len & reg_dma_burst_len will be updated by dma block finish. 0: updated by frame."]
    #[inline(always)]
    pub fn dma_cfg_upd_by_blk(&mut self) -> crate::BitWriter<'_, DMA_REQ_CFG_SPEC> {
        <crate::BitWriter<'_, DMA_REQ_CFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 16 - 1: mask dma request when reading frame info. 0: disable mask."]
    #[inline(always)]
    pub fn dma_force_rd_status(&mut self) -> crate::BitWriter<'_, DMA_REQ_CFG_SPEC> {
        <crate::BitWriter<'_, DMA_REQ_CFG_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - 0: dma as flow controller. 1: csi_bridge as flow controller"]
    #[inline(always)]
    pub fn csi_dma_flow_controller(&mut self) -> crate::BitWriter<'_, DMA_REQ_CFG_SPEC> {
        <crate::BitWriter<'_, DMA_REQ_CFG_SPEC>>::new(self, 17)
    }
}
#[doc = "`DMA_REQ_CFG` register"]
pub struct DMA_REQ_CFG_SPEC;
unsafe impl crate::RegisterSpec for DMA_REQ_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0002_0080;
}
