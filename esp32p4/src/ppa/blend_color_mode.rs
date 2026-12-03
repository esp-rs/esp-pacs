#[doc = "Register `BLEND_COLOR_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEND_COLOR_MODE` writer"]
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
    #[doc = "Bits 0:3 - The source image color mode for background plane. 0: ARGB8888. 1: RGB888. 2: RGB565. 3: Reserved. 4: L8. 5: L4. 8: YUV420. 9: YUV422. 12:GRAY"]
    #[inline(always)]
    pub fn blend0_rx_cm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - The source image color mode for foreground plane. 0: ARGB8888. 1: RGB888. 2: RGB565. 3: Reserved. 4: L8. 5: L4. 6: A8. 7: A4."]
    #[inline(always)]
    pub fn blend1_rx_cm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - The destination image color mode for output of blender. 0: ARGB8888. 1: RGB888. 2: RGB565. 3: Reserved. 8: YUV420. 9: YUV422. 12:GRAY"]
    #[inline(always)]
    pub fn blend_tx_cm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12 - YUV input range when blend0 rx cm is yuv. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn blend0_rx_yuv_range(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - YUV output range when blend tx cm is yuv. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn blend_tx_yuv_range(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - YUV to RGB protocal when blend0 rx cm is yuv. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn blend0_rx_yuv2rgb_protocal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - RGB to YUV protocal when blend tx cm is yuv. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn blend_tx_rgb2yuv_protocal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:17 - YUV422 input byte order when reg_sr_rx_cm is 4'd9. 0: YVYU, 1:YUYV, 2: VYUY, 3: UYVY"]
    #[inline(always)]
    pub fn blend0_rx_yuv422_byte_order(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - The source image color mode for background plane. 0: ARGB8888. 1: RGB888. 2: RGB565. 3: Reserved. 4: L8. 5: L4. 8: YUV420. 9: YUV422. 12:GRAY"]
    #[inline(always)]
    pub fn blend0_rx_cm(&mut self) -> crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 4> {
        <crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - The source image color mode for foreground plane. 0: ARGB8888. 1: RGB888. 2: RGB565. 3: Reserved. 4: L8. 5: L4. 6: A8. 7: A4."]
    #[inline(always)]
    pub fn blend1_rx_cm(&mut self) -> crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 4> {
        <crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - The destination image color mode for output of blender. 0: ARGB8888. 1: RGB888. 2: RGB565. 3: Reserved. 8: YUV420. 9: YUV422. 12:GRAY"]
    #[inline(always)]
    pub fn blend_tx_cm(&mut self) -> crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 4> {
        <crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bit 12 - YUV input range when blend0 rx cm is yuv. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn blend0_rx_yuv_range(&mut self) -> crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - YUV output range when blend tx cm is yuv. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn blend_tx_yuv_range(&mut self) -> crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - YUV to RGB protocal when blend0 rx cm is yuv. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn blend0_rx_yuv2rgb_protocal(&mut self) -> crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - RGB to YUV protocal when blend tx cm is yuv. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn blend_tx_rgb2yuv_protocal(&mut self) -> crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_COLOR_MODE_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:17 - YUV422 input byte order when reg_sr_rx_cm is 4'd9. 0: YVYU, 1:YUYV, 2: VYUY, 3: UYVY"]
    #[inline(always)]
    pub fn blend0_rx_yuv422_byte_order(
        &mut self,
    ) -> crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 2> {
        <crate::FieldWriter<'_, BLEND_COLOR_MODE_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`BLEND_COLOR_MODE` register"]
pub struct BLEND_COLOR_MODE_SPEC;
unsafe impl crate::RegisterSpec for BLEND_COLOR_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
