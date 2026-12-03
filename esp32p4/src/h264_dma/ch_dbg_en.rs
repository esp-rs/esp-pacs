#[doc = "Register `CH_DBG_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH_DBG_EN` writer"]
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
    #[doc = "Bit 0 - configures whether to enable out channel 0 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch0_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - configures whether to enable out channel 1 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch1_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - configures whether to enable out channel 2 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch2_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - configures whether to enable out channel 3 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch3_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - configures whether to enable out channel 4 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch4_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 16 - configures whether to enable in channel 0 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch0_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - configures whether to enable in channel 1 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch1_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - configures whether to enable in channel 2 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch2_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - configures whether to enable in channel 3 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch3_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - configures whether to enable in channel 4 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch4_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - configures whether to enable in channel 5 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch5_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - configures whether to enable out channel 0 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch0_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - configures whether to enable out channel 1 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch1_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - configures whether to enable out channel 2 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch2_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - configures whether to enable out channel 3 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch3_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - configures whether to enable out channel 4 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_out_ch4_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 16 - configures whether to enable in channel 0 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch0_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - configures whether to enable in channel 1 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch1_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - configures whether to enable in channel 2 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch2_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - configures whether to enable in channel 3 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch3_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - configures whether to enable in channel 4 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch4_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - configures whether to enable in channel 5 debug. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn h264_in_ch5_dbg_en(&mut self) -> crate::BitWriter<'_, CH_DBG_EN_SPEC> {
        <crate::BitWriter<'_, CH_DBG_EN_SPEC>>::new(self, 21)
    }
}
#[doc = "`CH_DBG_EN` register"]
pub struct CH_DBG_EN_SPEC;
unsafe impl crate::RegisterSpec for CH_DBG_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
