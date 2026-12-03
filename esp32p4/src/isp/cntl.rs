#[doc = "Register `CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CNTL` writer"]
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
    #[doc = "Bit 0 - this bit configures mipi input data enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn mipi_data_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures isp global enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn isp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - this bit configures blc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn blc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - this bit configures dpc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - this bit configures bf enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn bf_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - this bit configures lsc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn lsc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - this bit configures demosaic enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn demosaic_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - this bit configures median enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn median_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - this bit configures ccm enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn ccm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - this bit configures gamma enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - this bit configures rgb2yuv enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn rgb2yuv_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - this bit configures sharp enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn sharp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - this bit configures color enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn color_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - this bit configures yuv2rgb enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn yuv2rgb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - this bit configures ae enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn ae_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - this bit configures af enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn af_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - this bit configures awb enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn awb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - this bit configures hist enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn hist_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - this bit configures crop enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn crop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - this bit configures wbg enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn wbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 24 - select input idi data byte_endian_order when isp is bypass, 0: csi_data\\[31:0\\], 1: {\\[7:0\\], \\[15:8\\], \\[23:16\\], \\[31:24\\]}"]
    #[inline(always)]
    pub fn byte_endian_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - this field configures input data type, 0:RAW8 1:RAW10 2:RAW12"]
    #[inline(always)]
    pub fn isp_data_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - this field configures input data source, 0:CSI HOST 1:CAM 2:DMA"]
    #[inline(always)]
    pub fn isp_in_src(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:31 - this field configures pixel output type, 0: RAW8 1: YUV422 2: RGB888 3: YUV420 4: RGB565"]
    #[inline(always)]
    pub fn isp_out_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures mipi input data enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn mipi_data_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures isp global enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn isp_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - this bit configures blc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn blc_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - this bit configures dpc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpc_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - this bit configures bf enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn bf_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - this bit configures lsc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn lsc_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - this bit configures demosaic enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn demosaic_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - this bit configures median enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn median_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - this bit configures ccm enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn ccm_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - this bit configures gamma enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - this bit configures rgb2yuv enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn rgb2yuv_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - this bit configures sharp enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn sharp_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - this bit configures color enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn color_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - this bit configures yuv2rgb enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn yuv2rgb_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - this bit configures ae enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn ae_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - this bit configures af enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn af_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - this bit configures awb enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn awb_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - this bit configures hist enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn hist_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - this bit configures crop enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn crop_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - this bit configures wbg enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn wbg_en(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 24 - select input idi data byte_endian_order when isp is bypass, 0: csi_data\\[31:0\\], 1: {\\[7:0\\], \\[15:8\\], \\[23:16\\], \\[31:24\\]}"]
    #[inline(always)]
    pub fn byte_endian_order(&mut self) -> crate::BitWriter<'_, CNTL_SPEC> {
        <crate::BitWriter<'_, CNTL_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26 - this field configures input data type, 0:RAW8 1:RAW10 2:RAW12"]
    #[inline(always)]
    pub fn isp_data_type(&mut self) -> crate::FieldWriter<'_, CNTL_SPEC, 2> {
        <crate::FieldWriter<'_, CNTL_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bits 27:28 - this field configures input data source, 0:CSI HOST 1:CAM 2:DMA"]
    #[inline(always)]
    pub fn isp_in_src(&mut self) -> crate::FieldWriter<'_, CNTL_SPEC, 2> {
        <crate::FieldWriter<'_, CNTL_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bits 29:31 - this field configures pixel output type, 0: RAW8 1: YUV422 2: RGB888 3: YUV420 4: RGB565"]
    #[inline(always)]
    pub fn isp_out_type(&mut self) -> crate::FieldWriter<'_, CNTL_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`CNTL` register"]
pub struct CNTL_SPEC;
unsafe impl crate::RegisterSpec for CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_2442;
}
