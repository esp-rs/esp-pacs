#[doc = "Register `INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_ENA` writer"]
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
    #[doc = "Bit 0 - Enable bit: Write 1 to enable H264_DB_TMP_READY_INT."]
    #[inline(always)]
    pub fn db_tmp_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable bit: Write 1 to enable H264_REC_READY_INT."]
    #[inline(always)]
    pub fn rec_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enable bit: Write 1 to enable H264_FRAME_DONE_INT."]
    #[inline(always)]
    pub fn frame_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Enable bit: Write 1 to enable H264_DMA_MOVE_2MB_LINE_DONE_INT."]
    #[inline(always)]
    pub fn dma_move_2mb_line_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Enable bit: Write 1 to enable H264_BS_BUFFER_OVERFLOW_INT."]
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
    #[doc = "Bit 0 - Enable bit: Write 1 to enable H264_DB_TMP_READY_INT."]
    #[inline(always)]
    pub fn db_tmp_ready(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Enable bit: Write 1 to enable H264_REC_READY_INT."]
    #[inline(always)]
    pub fn rec_ready(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Enable bit: Write 1 to enable H264_FRAME_DONE_INT."]
    #[inline(always)]
    pub fn frame_done(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Enable bit: Write 1 to enable H264_DMA_MOVE_2MB_LINE_DONE_INT."]
    #[inline(always)]
    pub fn dma_move_2mb_line_done(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Enable bit: Write 1 to enable H264_BS_BUFFER_OVERFLOW_INT."]
    #[inline(always)]
    pub fn bs_buffer_overflow(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 4)
    }
}
#[doc = "`INT_ENA` register"]
pub struct INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
