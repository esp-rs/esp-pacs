#[doc = "Register `SYS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_CTRL` writer"]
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
    #[doc = "Bit 2 - Configures H264 running mode. When field H264_DUAL_STREAM_MODE is set to 1, this field must be set to 1 too.\\\\0: GOP mode. Before every GOP first frame start, need reconfig reference frame DMA\\\\1: Frame mode. Before every frame start, need reconfig reference frame DMA"]
    #[inline(always)]
    pub fn frame_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to start encoding one frame.\\\\0: Invalid. No effect\\\\1: Start encoding one frame"]
    #[inline(always)]
    pub fn frame_start(&mut self) -> crate::BitWriter<'_, SYS_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to start moving reference data from external mem.\\\\0: Invalid. No effect\\\\1: H264 start moving two MB lines of reference frame from external mem to internal mem"]
    #[inline(always)]
    pub fn dma_move_start(&mut self) -> crate::BitWriter<'_, SYS_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures H264 running mode. When field H264_DUAL_STREAM_MODE is set to 1, this field must be set to 1 too.\\\\0: GOP mode. Before every GOP first frame start, need reconfig reference frame DMA\\\\1: Frame mode. Before every frame start, need reconfig reference frame DMA"]
    #[inline(always)]
    pub fn frame_mode(&mut self) -> crate::BitWriter<'_, SYS_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to reset H264 ip.\\\\0: Invalid. No effect\\\\1: Reset H264 ip"]
    #[inline(always)]
    pub fn sys_rst_pulse(&mut self) -> crate::BitWriter<'_, SYS_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_CTRL_SPEC>>::new(self, 3)
    }
}
#[doc = "`SYS_CTRL` register"]
pub struct SYS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SYS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
