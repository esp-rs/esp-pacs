#[doc = "Register `INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - write 1 to clear input data type error"]
    #[inline(always)]
    pub fn isp_data_type_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - write 1 to clear isp input fifo overflow"]
    #[inline(always)]
    pub fn isp_async_fifo_ovf(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - write 1 to clear isp input buffer full"]
    #[inline(always)]
    pub fn isp_buf_full(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - write 1 to clear hnum and vnum setting format error"]
    #[inline(always)]
    pub fn isp_hvnum_setting_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - write 1 to clear setting invalid reg_data_type"]
    #[inline(always)]
    pub fn isp_data_type_setting_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - write 1 to clear hnum setting unmatch with mipi input"]
    #[inline(always)]
    pub fn isp_mipi_hnum_unmatch(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - write 1 to clear dpc check done"]
    #[inline(always)]
    pub fn dpc_check_done(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - write 1 to clear gamma setting error"]
    #[inline(always)]
    pub fn gamma_xcoord_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - write 1 to clear ae monitor"]
    #[inline(always)]
    pub fn ae_monitor(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - write 1 to clear ae"]
    #[inline(always)]
    pub fn ae_frame_done(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - write 1 to clear af statistic"]
    #[inline(always)]
    pub fn af_fdone(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - write 1 to clear af monitor"]
    #[inline(always)]
    pub fn af_env(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - write 1 to clear awb"]
    #[inline(always)]
    pub fn awb_fdone(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - write 1 to clear histogram"]
    #[inline(always)]
    pub fn hist_fdone(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - write 1 to clear isp frame end"]
    #[inline(always)]
    pub fn frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - write 1 to clear blc frame done"]
    #[inline(always)]
    pub fn blc_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - write 1 to clear lsc frame done"]
    #[inline(always)]
    pub fn lsc_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - write 1 to clear dpc frame done"]
    #[inline(always)]
    pub fn dpc_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - write 1 to clear bf frame done"]
    #[inline(always)]
    pub fn bf_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - write 1 to clear demosaic frame done"]
    #[inline(always)]
    pub fn demosaic_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - write 1 to clear median frame done"]
    #[inline(always)]
    pub fn median_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - write 1 to clear ccm frame done"]
    #[inline(always)]
    pub fn ccm_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - write 1 to clear gamma frame done"]
    #[inline(always)]
    pub fn gamma_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - write 1 to clear rgb2yuv frame done"]
    #[inline(always)]
    pub fn rgb2yuv_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - write 1 to clear sharp frame done"]
    #[inline(always)]
    pub fn sharp_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - write 1 to clear color frame done"]
    #[inline(always)]
    pub fn color_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - write 1 to clear yuv2rgb frame done"]
    #[inline(always)]
    pub fn yuv2rgb_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - write 1 to clear isp_tail idi frame_end"]
    #[inline(always)]
    pub fn tail_idi_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - write 1 to clear real input frame end of isp_input"]
    #[inline(always)]
    pub fn header_idi_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - write 1 to clear crop frame done"]
    #[inline(always)]
    pub fn crop_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - write 1 to clear wbg frame done"]
    #[inline(always)]
    pub fn wbg_frame(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - write 1 to clear crop error"]
    #[inline(always)]
    pub fn crop_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0xffff_ffff;
}
