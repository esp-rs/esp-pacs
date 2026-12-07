#[doc = "Register `CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_EN` writer"]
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
    #[doc = "Bit 0 - this bit configures the clk force on of isp reg. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures the clk force on of blc. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_blc_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - this bit configures the clk force on of dpc. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_dpc_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - this bit configures the clk force on of bf. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_bf_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - this bit configures the clk force on of lsc. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_lsc_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - this bit configures the clk force on of demosaic. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_demosaic_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - this bit configures the clk force on of median. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_median_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - this bit configures the clk force on of ccm. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_ccm_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - this bit configures the clk force on of gamma. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_gamma_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - this bit configures the clk force on of rgb2yuv. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_rgb2yuv_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - this bit configures the clk force on of sharp. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_sharp_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - this bit configures the clk force on of color. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_color_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - this bit configures the clk force on of yuv2rgb. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_yuv2rgb_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - this bit configures the clk force on of ae. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_ae_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - this bit configures the clk force on of af. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_af_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - this bit configures the clk force on of awb. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_awb_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - this bit configures the clk force on of hist. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_hist_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - this bit configures the clk force on of mipi idi input. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_mipi_idi_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - this bit configures the clk force on of all isp memory. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn isp_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - this bit configures the clk force on of crop. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_crop_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - this bit configures the clk force on of wbg. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_wbg_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures the clk force on of isp reg. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures the clk force on of blc. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_blc_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - this bit configures the clk force on of dpc. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_dpc_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - this bit configures the clk force on of bf. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_bf_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - this bit configures the clk force on of lsc. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_lsc_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - this bit configures the clk force on of demosaic. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_demosaic_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - this bit configures the clk force on of median. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_median_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - this bit configures the clk force on of ccm. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_ccm_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - this bit configures the clk force on of gamma. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_gamma_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - this bit configures the clk force on of rgb2yuv. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_rgb2yuv_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - this bit configures the clk force on of sharp. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_sharp_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - this bit configures the clk force on of color. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_color_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - this bit configures the clk force on of yuv2rgb. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_yuv2rgb_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - this bit configures the clk force on of ae. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_ae_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - this bit configures the clk force on of af. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_af_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - this bit configures the clk force on of awb. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_awb_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - this bit configures the clk force on of hist. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_hist_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - this bit configures the clk force on of mipi idi input. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_mipi_idi_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - this bit configures the clk force on of all isp memory. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn isp_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - this bit configures the clk force on of crop. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_crop_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - this bit configures the clk force on of wbg. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn clk_wbg_force_on(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 20)
    }
}
#[doc = "`CLK_EN` register"]
pub struct CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
