#[doc = "Register `INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_RAW` writer"]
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
    #[doc = "Bit 0 - Raw status bit: The raw interrupt status of H264_DB_TMP_READY_INT. Triggered when H264 written enough db tmp pixel."]
    #[inline(always)]
    pub fn db_tmp_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Raw status bit: The raw interrupt status of H264_REC_READY_INT. Triggered when H264 encoding enough reconstruct pixel."]
    #[inline(always)]
    pub fn rec_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Raw status bit: The raw interrupt status of H264_FRAME_DONE_INT. Triggered when H264 encoding one frame done."]
    #[inline(always)]
    pub fn frame_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Raw status bit: The raw interrupt status of H264_DMA_MOVE_2MB_LINE_DONE_INT. Triggered when H264 move two MB lines of reference frame from external mem to internal mem done."]
    #[inline(always)]
    pub fn dma_move_2mb_line_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Raw status bit: The raw interrupt status of H264_BS_BUFFER_OVERFLOW_INT. Triggered when H264 bit stream buffer overflow."]
    #[inline(always)]
    pub fn bs_buffer_overflow(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Raw status bit: The raw interrupt status of H264_DB_TMP_READY_INT. Triggered when H264 written enough db tmp pixel."]
    #[inline(always)]
    pub fn db_tmp_ready(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Raw status bit: The raw interrupt status of H264_REC_READY_INT. Triggered when H264 encoding enough reconstruct pixel."]
    #[inline(always)]
    pub fn rec_ready(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Raw status bit: The raw interrupt status of H264_FRAME_DONE_INT. Triggered when H264 encoding one frame done."]
    #[inline(always)]
    pub fn frame_done(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Raw status bit: The raw interrupt status of H264_DMA_MOVE_2MB_LINE_DONE_INT. Triggered when H264 move two MB lines of reference frame from external mem to internal mem done."]
    #[inline(always)]
    pub fn dma_move_2mb_line_done(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Raw status bit: The raw interrupt status of H264_BS_BUFFER_OVERFLOW_INT. Triggered when H264 bit stream buffer overflow."]
    #[inline(always)]
    pub fn bs_buffer_overflow(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 4)
    }
}
#[doc = "`INT_RAW` register"]
pub struct INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
