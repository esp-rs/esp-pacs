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
#[doc = "The source image color mode for Scaling and Rotating engine Rx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SRM_COLOR_MODE {
    #[doc = "0: ARGB8888."]
    Argb8888 = 0,
    #[doc = "1: RGB888."]
    Rgb888   = 1,
    #[doc = "2: RGB565."]
    Rgb565   = 2,
    #[doc = "8: YUV420."]
    Yuv420   = 8,
    #[doc = "9: YUV422 (chip rev >= v3.0)."]
    Yuv422   = 9,
    #[doc = "12: GRAY8 (chip rev >= v3.0)."]
    Gray8    = 12,
}
impl From<SRM_COLOR_MODE> for u8 {
    #[inline(always)]
    fn from(variant: SRM_COLOR_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SRM_COLOR_MODE {
    type Ux = u8;
}
impl crate::IsEnum for SRM_COLOR_MODE {}
impl crate::FieldReader<SRM_COLOR_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SRM_COLOR_MODE> {
        match self.bits {
            0 => Some(SRM_COLOR_MODE::Argb8888),
            1 => Some(SRM_COLOR_MODE::Rgb888),
            2 => Some(SRM_COLOR_MODE::Rgb565),
            8 => Some(SRM_COLOR_MODE::Yuv420),
            9 => Some(SRM_COLOR_MODE::Yuv422),
            12 => Some(SRM_COLOR_MODE::Gray8),
            _ => None,
        }
    }
    #[doc = "ARGB8888."]
    #[inline(always)]
    pub fn is_argb8888(&self) -> bool {
        *self == SRM_COLOR_MODE::Argb8888
    }
    #[doc = "RGB888."]
    #[inline(always)]
    pub fn is_rgb888(&self) -> bool {
        *self == SRM_COLOR_MODE::Rgb888
    }
    #[doc = "RGB565."]
    #[inline(always)]
    pub fn is_rgb565(&self) -> bool {
        *self == SRM_COLOR_MODE::Rgb565
    }
    #[doc = "YUV420."]
    #[inline(always)]
    pub fn is_yuv420(&self) -> bool {
        *self == SRM_COLOR_MODE::Yuv420
    }
    #[doc = "YUV422 (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn is_yuv422(&self) -> bool {
        *self == SRM_COLOR_MODE::Yuv422
    }
    #[doc = "GRAY8 (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn is_gray8(&self) -> bool {
        *self == SRM_COLOR_MODE::Gray8
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, SRM_COLOR_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "ARGB8888."]
    #[inline(always)]
    pub fn argb8888(self) -> &'a mut REG::W {
        self.variant(SRM_COLOR_MODE::Argb8888)
    }
    #[doc = "RGB888."]
    #[inline(always)]
    pub fn rgb888(self) -> &'a mut REG::W {
        self.variant(SRM_COLOR_MODE::Rgb888)
    }
    #[doc = "RGB565."]
    #[inline(always)]
    pub fn rgb565(self) -> &'a mut REG::W {
        self.variant(SRM_COLOR_MODE::Rgb565)
    }
    #[doc = "YUV420."]
    #[inline(always)]
    pub fn yuv420(self) -> &'a mut REG::W {
        self.variant(SRM_COLOR_MODE::Yuv420)
    }
    #[doc = "YUV422 (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn yuv422(self) -> &'a mut REG::W {
        self.variant(SRM_COLOR_MODE::Yuv422)
    }
    #[doc = "GRAY8 (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn gray8(self) -> &'a mut REG::W {
        self.variant(SRM_COLOR_MODE::Gray8)
    }
}
#[doc = "YUV input range when reg_sr_rx_cm is 4'd8. 0: limit range. 1: full range\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YUV_RANGE {
    #[doc = "0: Limited range (16-235 for Y, 16-240 for UV)."]
    Limit = 0,
    #[doc = "1: Full range (0-255)."]
    Full  = 1,
}
impl From<YUV_RANGE> for bool {
    #[inline(always)]
    fn from(variant: YUV_RANGE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<YUV_RANGE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> YUV_RANGE {
        match self.bits {
            false => YUV_RANGE::Limit,
            true => YUV_RANGE::Full,
        }
    }
    #[doc = "Limited range (16-235 for Y, 16-240 for UV)."]
    #[inline(always)]
    pub fn is_limit(&self) -> bool {
        *self == YUV_RANGE::Limit
    }
    #[doc = "Full range (0-255)."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == YUV_RANGE::Full
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, YUV_RANGE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Limited range (16-235 for Y, 16-240 for UV)."]
    #[inline(always)]
    pub fn limit(self) -> &'a mut REG::W {
        self.variant(YUV_RANGE::Limit)
    }
    #[doc = "Full range (0-255)."]
    #[inline(always)]
    pub fn full(self) -> &'a mut REG::W {
        self.variant(YUV_RANGE::Full)
    }
}
#[doc = "YUV to RGB protocal when reg_sr_rx_cm is 4'd8. 0: BT601. 1: BT709\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YUV_PROTOCOL {
    #[doc = "0: BT.601 standard."]
    Bt601 = 0,
    #[doc = "1: BT.709 standard."]
    Bt709 = 1,
}
impl From<YUV_PROTOCOL> for bool {
    #[inline(always)]
    fn from(variant: YUV_PROTOCOL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<YUV_PROTOCOL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> YUV_PROTOCOL {
        match self.bits {
            false => YUV_PROTOCOL::Bt601,
            true => YUV_PROTOCOL::Bt709,
        }
    }
    #[doc = "BT.601 standard."]
    #[inline(always)]
    pub fn is_bt601(&self) -> bool {
        *self == YUV_PROTOCOL::Bt601
    }
    #[doc = "BT.709 standard."]
    #[inline(always)]
    pub fn is_bt709(&self) -> bool {
        *self == YUV_PROTOCOL::Bt709
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, YUV_PROTOCOL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "BT.601 standard."]
    #[inline(always)]
    pub fn bt601(self) -> &'a mut REG::W {
        self.variant(YUV_PROTOCOL::Bt601)
    }
    #[doc = "BT.709 standard."]
    #[inline(always)]
    pub fn bt709(self) -> &'a mut REG::W {
        self.variant(YUV_PROTOCOL::Bt709)
    }
}
#[doc = "YUV422 input byte order when reg_sr_rx_cm is 4'd9. 0: YVYU, 1:YUYV, 2: VYUY, 3: UYVY\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum YUV422BYTE_ORDER {
    #[doc = "0: UYVY."]
    Uyvy = 0,
    #[doc = "1: VYUY."]
    Vyuy = 1,
    #[doc = "2: YUYV."]
    Yuyv = 2,
    #[doc = "3: YVYU."]
    Yvyu = 3,
}
impl From<YUV422BYTE_ORDER> for u8 {
    #[inline(always)]
    fn from(variant: YUV422BYTE_ORDER) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for YUV422BYTE_ORDER {
    type Ux = u8;
}
impl crate::IsEnum for YUV422BYTE_ORDER {}
impl crate::FieldReader<YUV422BYTE_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> YUV422BYTE_ORDER {
        match self.bits {
            0 => YUV422BYTE_ORDER::Uyvy,
            1 => YUV422BYTE_ORDER::Vyuy,
            2 => YUV422BYTE_ORDER::Yuyv,
            3 => YUV422BYTE_ORDER::Yvyu,
            _ => unreachable!(),
        }
    }
    #[doc = "UYVY."]
    #[inline(always)]
    pub fn is_uyvy(&self) -> bool {
        *self == YUV422BYTE_ORDER::Uyvy
    }
    #[doc = "VYUY."]
    #[inline(always)]
    pub fn is_vyuy(&self) -> bool {
        *self == YUV422BYTE_ORDER::Vyuy
    }
    #[doc = "YUYV."]
    #[inline(always)]
    pub fn is_yuyv(&self) -> bool {
        *self == YUV422BYTE_ORDER::Yuyv
    }
    #[doc = "YVYU."]
    #[inline(always)]
    pub fn is_yvyu(&self) -> bool {
        *self == YUV422BYTE_ORDER::Yvyu
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, YUV422BYTE_ORDER, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "UYVY."]
    #[inline(always)]
    pub fn uyvy(self) -> &'a mut REG::W {
        self.variant(YUV422BYTE_ORDER::Uyvy)
    }
    #[doc = "VYUY."]
    #[inline(always)]
    pub fn vyuy(self) -> &'a mut REG::W {
        self.variant(YUV422BYTE_ORDER::Vyuy)
    }
    #[doc = "YUYV."]
    #[inline(always)]
    pub fn yuyv(self) -> &'a mut REG::W {
        self.variant(YUV422BYTE_ORDER::Yuyv)
    }
    #[doc = "YVYU."]
    #[inline(always)]
    pub fn yvyu(self) -> &'a mut REG::W {
        self.variant(YUV422BYTE_ORDER::Yvyu)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - The source image color mode for Scaling and Rotating engine Rx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved."]
    #[inline(always)]
    pub fn srm_rx_cm(&self) -> crate::FieldReader<SRM_COLOR_MODE> {
        <crate::FieldReader<SRM_COLOR_MODE>>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - The destination image color mode for Scaling and Rotating engine Tx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved."]
    #[inline(always)]
    pub fn srm_tx_cm(&self) -> crate::FieldReader<SRM_COLOR_MODE> {
        <crate::FieldReader<SRM_COLOR_MODE>>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - YUV input range when reg_sr_rx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_rx_range(&self) -> crate::BitReader<YUV_RANGE> {
        <crate::BitReader<YUV_RANGE>>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - YUV output range when reg_sr_tx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_tx_range(&self) -> crate::BitReader<YUV_RANGE> {
        <crate::BitReader<YUV_RANGE>>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - YUV to RGB protocal when reg_sr_rx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn yuv2rgb_protocal(&self) -> crate::BitReader<YUV_PROTOCOL> {
        <crate::BitReader<YUV_PROTOCOL>>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - RGB to YUV protocal when reg_sr_tx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn rgb2yuv_protocal(&self) -> crate::BitReader<YUV_PROTOCOL> {
        <crate::BitReader<YUV_PROTOCOL>>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - YUV422 input byte order when reg_sr_rx_cm is 4'd9. 0: YVYU, 1:YUYV, 2: VYUY, 3: UYVY"]
    #[inline(always)]
    pub fn yuv422_rx_byte_order(&self) -> crate::FieldReader<YUV422BYTE_ORDER> {
        <crate::FieldReader<YUV422BYTE_ORDER>>::new(((self.bits >> 12) & 3) as u8)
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
    pub fn srm_rx_cm(&mut self) -> crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4, SRM_COLOR_MODE> {
        <crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4, SRM_COLOR_MODE>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - The destination image color mode for Scaling and Rotating engine Tx. 0: ARGB8888. 1: RGB888. 2: RGB565. 8: YUV420. 9: YUV422. 12: GRAY. others: Reserved."]
    #[inline(always)]
    pub fn srm_tx_cm(&mut self) -> crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4, SRM_COLOR_MODE> {
        <crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 4, SRM_COLOR_MODE>>::new(self, 4)
    }
    #[doc = "Bit 8 - YUV input range when reg_sr_rx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_rx_range(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_RANGE> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_RANGE>>::new(self, 8)
    }
    #[doc = "Bit 9 - YUV output range when reg_sr_tx_cm is 4'd8. 0: limit range. 1: full range"]
    #[inline(always)]
    pub fn yuv_tx_range(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_RANGE> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_RANGE>>::new(self, 9)
    }
    #[doc = "Bit 10 - YUV to RGB protocal when reg_sr_rx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn yuv2rgb_protocal(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_PROTOCOL> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_PROTOCOL>>::new(self, 10)
    }
    #[doc = "Bit 11 - RGB to YUV protocal when reg_sr_tx_cm is 4'd8. 0: BT601. 1: BT709"]
    #[inline(always)]
    pub fn rgb2yuv_protocal(&mut self) -> crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_PROTOCOL> {
        <crate::BitWriter<'_, SRM_COLOR_MODE_SPEC, YUV_PROTOCOL>>::new(self, 11)
    }
    #[doc = "Bits 12:13 - YUV422 input byte order when reg_sr_rx_cm is 4'd9. 0: YVYU, 1:YUYV, 2: VYUY, 3: UYVY"]
    #[inline(always)]
    pub fn yuv422_rx_byte_order(
        &mut self,
    ) -> crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 2, YUV422BYTE_ORDER, crate::Safe> {
        <crate::FieldWriter<'_, SRM_COLOR_MODE_SPEC, 2, YUV422BYTE_ORDER, crate::Safe>>::new(
            self, 12,
        )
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
