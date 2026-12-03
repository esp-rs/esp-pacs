#[doc = "Register `INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - the raw interrupt status of input data type error. isp only support RGB bayer data type, other type will report type_err_int"]
    #[inline(always)]
    pub fn isp_data_type_err(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - the raw interrupt status of isp input fifo overflow"]
    #[inline(always)]
    pub fn isp_async_fifo_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - the raw interrupt status of isp input buffer full"]
    #[inline(always)]
    pub fn isp_buf_full(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - the raw interrupt status of hnum and vnum setting format error"]
    #[inline(always)]
    pub fn isp_hvnum_setting_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - the raw interrupt status of setting invalid reg_data_type"]
    #[inline(always)]
    pub fn isp_data_type_setting_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - the raw interrupt status of hnum setting unmatch with mipi input"]
    #[inline(always)]
    pub fn isp_mipi_hnum_unmatch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - the raw interrupt status of dpc check done"]
    #[inline(always)]
    pub fn dpc_check_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - the raw interrupt status of gamma setting error. it report the sum of the lengths represented by reg_gamma_x00~x0F isn't equal to 256"]
    #[inline(always)]
    pub fn gamma_xcoord_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - the raw interrupt status of ae monitor"]
    #[inline(always)]
    pub fn ae_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - the raw interrupt status of ae."]
    #[inline(always)]
    pub fn ae_frame_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - the raw interrupt status of af statistic. when auto_update enable, each frame done will send one int pulse when manual_update, each time when write 1 to reg_manual_update will send a int pulse when next frame done"]
    #[inline(always)]
    pub fn af_fdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - the raw interrupt status of af monitor. send a int pulse when env_det function enabled and environment changes detected"]
    #[inline(always)]
    pub fn af_env(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - the raw interrupt status of awb. send a int pulse when statistic of one awb frame done"]
    #[inline(always)]
    pub fn awb_fdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - the raw interrupt status of histogram. send a int pulse when statistic of one frame histogram done"]
    #[inline(always)]
    pub fn hist_fdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - the raw interrupt status of isp frame end"]
    #[inline(always)]
    pub fn frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - the raw interrupt status of blc frame done"]
    #[inline(always)]
    pub fn blc_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - the raw interrupt status of lsc frame done"]
    #[inline(always)]
    pub fn lsc_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - the raw interrupt status of dpc frame done"]
    #[inline(always)]
    pub fn dpc_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - the raw interrupt status of bf frame done"]
    #[inline(always)]
    pub fn bf_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - the raw interrupt status of demosaic frame done"]
    #[inline(always)]
    pub fn demosaic_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - the raw interrupt status of median frame done"]
    #[inline(always)]
    pub fn median_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - the raw interrupt status of ccm frame done"]
    #[inline(always)]
    pub fn ccm_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - the raw interrupt status of gamma frame done"]
    #[inline(always)]
    pub fn gamma_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - the raw interrupt status of rgb2yuv frame done"]
    #[inline(always)]
    pub fn rgb2yuv_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - the raw interrupt status of sharp frame done"]
    #[inline(always)]
    pub fn sharp_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - the raw interrupt status of color frame done"]
    #[inline(always)]
    pub fn color_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - the raw interrupt status of yuv2rgb frame done"]
    #[inline(always)]
    pub fn yuv2rgb_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - the raw interrupt status of isp_tail idi frame_end"]
    #[inline(always)]
    pub fn tail_idi_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - the raw interrupt status of real input frame end of isp_input"]
    #[inline(always)]
    pub fn header_idi_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - the raw interrupt status of crop frame done"]
    #[inline(always)]
    pub fn crop_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - the raw interrupt status of wbg frame done"]
    #[inline(always)]
    pub fn wbg_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - the raw interrupt status of crop error"]
    #[inline(always)]
    pub fn crop_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`INT_RAW` register"]
pub struct INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
