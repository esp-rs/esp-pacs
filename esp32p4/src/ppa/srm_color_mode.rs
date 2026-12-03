#[doc = "Register `SRM_COLOR_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRM_COLOR_MODE` writer"]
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
    #[doc = "Bits 0:3 - The source image color mode for Scaling and Rotating engine Rx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved."]
    #[inline(always)]
    pub fn srm_rx_cm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - The destination image color mode for Scaling and Rotating engine Tx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved."]
    #[inline(always)]
    pub fn srm_tx_cm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - YUV input range when reg_sr_rx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_rx_range(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - YUV output range when reg_sr_tx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_tx_range(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - YUV to RGB protocal when reg_sr_rx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn yuv2rgb_protocal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - RGB to YUV protocal when reg_sr_tx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn rgb2yuv_protocal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - YUV422 input byte order when reg_sr_rx_cm is 4'd9. 0: YVYU, 1:YUYV, 2: VYUY, 3: UYVY"]
    #[inline(always)]
    pub fn yuv422_rx_byte_order(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - The source image color mode for Scaling and Rotating engine Rx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved."]
    #[inline(always)]
    pub fn srm_rx_cm(&mut self) -> crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4> {
        <crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - The destination image color mode for Scaling and Rotating engine Tx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved."]
    #[inline(always)]
    pub fn srm_tx_cm(&mut self) -> crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4> {
        <crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8 - YUV input range when reg_sr_rx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_rx_range(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - YUV output range when reg_sr_tx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_tx_range(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - YUV to RGB protocal when reg_sr_rx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn yuv2rgb_protocal(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - RGB to YUV protocal when reg_sr_tx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn rgb2yuv_protocal(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:13 - YUV422 input byte order when reg_sr_rx_cm is 4'd9. 0: YVYU, 1:YUYV, 2: VYUY, 3: UYVY"]
    #[inline(always)]
    pub fn yuv422_rx_byte_order(&mut self) -> crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 2> {
        <crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 2>>::new(self, 12)
    }
}
#[doc = "`SRM_COLOR_MODE` register"]
pub struct SRM_COLOR_MODE_SPEC;
unsafe impl crate::RegisterSpec for SRM_COLOR_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
