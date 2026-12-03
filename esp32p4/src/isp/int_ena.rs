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
    #[doc = "Bit 0 - write 1 to enable input data type error"]
    #[inline(always)]
    pub fn isp_data_type_err(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - write 1 to enable isp input fifo overflow"]
    #[inline(always)]
    pub fn isp_async_fifo_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - write 1 to enable isp input buffer full"]
    #[inline(always)]
    pub fn isp_buf_full(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - write 1 to enable hnum and vnum setting format error"]
    #[inline(always)]
    pub fn isp_hvnum_setting_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - write 1 to enable setting invalid reg_data_type"]
    #[inline(always)]
    pub fn isp_data_type_setting_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - write 1 to enable hnum setting unmatch with mipi input"]
    #[inline(always)]
    pub fn isp_mipi_hnum_unmatch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - write 1 to enable dpc check done"]
    #[inline(always)]
    pub fn dpc_check_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - write 1 to enable gamma setting error"]
    #[inline(always)]
    pub fn gamma_xcoord_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - write 1 to enable ae monitor"]
    #[inline(always)]
    pub fn ae_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - write 1 to enable ae"]
    #[inline(always)]
    pub fn ae_frame_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - write 1 to enable af statistic"]
    #[inline(always)]
    pub fn af_fdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - write 1 to enable af monitor"]
    #[inline(always)]
    pub fn af_env(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - write 1 to enable awb"]
    #[inline(always)]
    pub fn awb_fdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - write 1 to enable histogram"]
    #[inline(always)]
    pub fn hist_fdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - write 1 to enable isp frame end"]
    #[inline(always)]
    pub fn frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - write 1 to enable blc frame done"]
    #[inline(always)]
    pub fn blc_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - write 1 to enable lsc frame done"]
    #[inline(always)]
    pub fn lsc_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - write 1 to enable dpc frame done"]
    #[inline(always)]
    pub fn dpc_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - write 1 to enable bf frame done"]
    #[inline(always)]
    pub fn bf_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - write 1 to enable demosaic frame done"]
    #[inline(always)]
    pub fn demosaic_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - write 1 to enable median frame done"]
    #[inline(always)]
    pub fn median_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - write 1 to enable ccm frame done"]
    #[inline(always)]
    pub fn ccm_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - write 1 to enable gamma frame done"]
    #[inline(always)]
    pub fn gamma_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - write 1 to enable rgb2yuv frame done"]
    #[inline(always)]
    pub fn rgb2yuv_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - write 1 to enable sharp frame done"]
    #[inline(always)]
    pub fn sharp_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - write 1 to enable color frame done"]
    #[inline(always)]
    pub fn color_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - write 1 to enable yuv2rgb frame done"]
    #[inline(always)]
    pub fn yuv2rgb_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - write 1 to enable isp_tail idi frame_end"]
    #[inline(always)]
    pub fn tail_idi_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - write 1 to enable real input frame end of isp_input"]
    #[inline(always)]
    pub fn header_idi_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - write 1 to enable crop frame done"]
    #[inline(always)]
    pub fn crop_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - write 1 to enable wbg frame done"]
    #[inline(always)]
    pub fn wbg_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - write 1 to enable crop error"]
    #[inline(always)]
    pub fn crop_err(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - write 1 to enable input data type error"]
    #[inline(always)]
    pub fn isp_data_type_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - write 1 to enable isp input fifo overflow"]
    #[inline(always)]
    pub fn isp_async_fifo_ovf(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - write 1 to enable isp input buffer full"]
    #[inline(always)]
    pub fn isp_buf_full(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - write 1 to enable hnum and vnum setting format error"]
    #[inline(always)]
    pub fn isp_hvnum_setting_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - write 1 to enable setting invalid reg_data_type"]
    #[inline(always)]
    pub fn isp_data_type_setting_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - write 1 to enable hnum setting unmatch with mipi input"]
    #[inline(always)]
    pub fn isp_mipi_hnum_unmatch(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - write 1 to enable dpc check done"]
    #[inline(always)]
    pub fn dpc_check_done(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - write 1 to enable gamma setting error"]
    #[inline(always)]
    pub fn gamma_xcoord_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - write 1 to enable ae monitor"]
    #[inline(always)]
    pub fn ae_monitor(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - write 1 to enable ae"]
    #[inline(always)]
    pub fn ae_frame_done(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - write 1 to enable af statistic"]
    #[inline(always)]
    pub fn af_fdone(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - write 1 to enable af monitor"]
    #[inline(always)]
    pub fn af_env(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - write 1 to enable awb"]
    #[inline(always)]
    pub fn awb_fdone(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - write 1 to enable histogram"]
    #[inline(always)]
    pub fn hist_fdone(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - write 1 to enable isp frame end"]
    #[inline(always)]
    pub fn frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - write 1 to enable blc frame done"]
    #[inline(always)]
    pub fn blc_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - write 1 to enable lsc frame done"]
    #[inline(always)]
    pub fn lsc_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - write 1 to enable dpc frame done"]
    #[inline(always)]
    pub fn dpc_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - write 1 to enable bf frame done"]
    #[inline(always)]
    pub fn bf_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - write 1 to enable demosaic frame done"]
    #[inline(always)]
    pub fn demosaic_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - write 1 to enable median frame done"]
    #[inline(always)]
    pub fn median_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - write 1 to enable ccm frame done"]
    #[inline(always)]
    pub fn ccm_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - write 1 to enable gamma frame done"]
    #[inline(always)]
    pub fn gamma_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - write 1 to enable rgb2yuv frame done"]
    #[inline(always)]
    pub fn rgb2yuv_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - write 1 to enable sharp frame done"]
    #[inline(always)]
    pub fn sharp_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - write 1 to enable color frame done"]
    #[inline(always)]
    pub fn color_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - write 1 to enable yuv2rgb frame done"]
    #[inline(always)]
    pub fn yuv2rgb_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - write 1 to enable isp_tail idi frame_end"]
    #[inline(always)]
    pub fn tail_idi_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - write 1 to enable real input frame end of isp_input"]
    #[inline(always)]
    pub fn header_idi_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - write 1 to enable crop frame done"]
    #[inline(always)]
    pub fn crop_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - write 1 to enable wbg frame done"]
    #[inline(always)]
    pub fn wbg_frame(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - write 1 to enable crop error"]
    #[inline(always)]
    pub fn crop_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 31)
    }
}
#[doc = "`INT_ENA` register"]
pub struct INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc3;
}
