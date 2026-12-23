#[doc = "Register `CAM_RGB_YUV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAM_RGB_YUV` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "In YUV-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format. 3: disabled. To enable YUV-to-YUV mode, LCD_CAM_CAM_CONV_TRANS_MODE must be set to 1.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CAM_CONV_YUV2YUV_MODE {
    #[doc = "0: Convert to YUV422 format."]
    Yuv422   = 0,
    #[doc = "1: Convert to YUV420 format."]
    Yuv420   = 1,
    #[doc = "2: Convert to YUV411 format."]
    Yuv411   = 2,
    #[doc = "3: YUV-to-YUV conversion disabled."]
    Disabled = 3,
}
impl From<CAM_CONV_YUV2YUV_MODE> for u8 {
    #[inline(always)]
    fn from(variant: CAM_CONV_YUV2YUV_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CAM_CONV_YUV2YUV_MODE {
    type Ux = u8;
}
impl crate::IsEnum for CAM_CONV_YUV2YUV_MODE {}
impl crate::FieldReader<CAM_CONV_YUV2YUV_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CAM_CONV_YUV2YUV_MODE {
        match self.bits {
            0 => CAM_CONV_YUV2YUV_MODE::Yuv422,
            1 => CAM_CONV_YUV2YUV_MODE::Yuv420,
            2 => CAM_CONV_YUV2YUV_MODE::Yuv411,
            3 => CAM_CONV_YUV2YUV_MODE::Disabled,
            _ => unreachable!(),
        }
    }
    #[doc = "Convert to YUV422 format."]
    #[inline(always)]
    pub fn is_yuv422(&self) -> bool {
        *self == CAM_CONV_YUV2YUV_MODE::Yuv422
    }
    #[doc = "Convert to YUV420 format."]
    #[inline(always)]
    pub fn is_yuv420(&self) -> bool {
        *self == CAM_CONV_YUV2YUV_MODE::Yuv420
    }
    #[doc = "Convert to YUV411 format."]
    #[inline(always)]
    pub fn is_yuv411(&self) -> bool {
        *self == CAM_CONV_YUV2YUV_MODE::Yuv411
    }
    #[doc = "YUV-to-YUV conversion disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == CAM_CONV_YUV2YUV_MODE::Disabled
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CAM_CONV_YUV2YUV_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Convert to YUV422 format."]
    #[inline(always)]
    pub fn yuv422(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_YUV2YUV_MODE::Yuv422)
    }
    #[doc = "Convert to YUV420 format."]
    #[inline(always)]
    pub fn yuv420(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_YUV2YUV_MODE::Yuv420)
    }
    #[doc = "Convert to YUV411 format."]
    #[inline(always)]
    pub fn yuv411(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_YUV2YUV_MODE::Yuv411)
    }
    #[doc = "YUV-to-YUV conversion disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_YUV2YUV_MODE::Disabled)
    }
}
#[doc = "In YUV-to-YUV mode and YUV-to-RGB mode, LCD_CAM_CAM_CONV_YUV_MODE decides the YUV mode of input data. 0: input data is in YUV422 format. 1: input data is in YUV420 format. 2: input data is in YUV411 format. In RGB-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CAM_CONV_YUV_MODE {
    #[doc = "0: YUV422 format."]
    Yuv422 = 0,
    #[doc = "1: YUV420 format."]
    Yuv420 = 1,
    #[doc = "2: YUV411 format."]
    Yuv411 = 2,
}
impl From<CAM_CONV_YUV_MODE> for u8 {
    #[inline(always)]
    fn from(variant: CAM_CONV_YUV_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CAM_CONV_YUV_MODE {
    type Ux = u8;
}
impl crate::IsEnum for CAM_CONV_YUV_MODE {}
impl crate::FieldReader<CAM_CONV_YUV_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CAM_CONV_YUV_MODE> {
        match self.bits {
            0 => Some(CAM_CONV_YUV_MODE::Yuv422),
            1 => Some(CAM_CONV_YUV_MODE::Yuv420),
            2 => Some(CAM_CONV_YUV_MODE::Yuv411),
            _ => None,
        }
    }
    #[doc = "YUV422 format."]
    #[inline(always)]
    pub fn is_yuv422(&self) -> bool {
        *self == CAM_CONV_YUV_MODE::Yuv422
    }
    #[doc = "YUV420 format."]
    #[inline(always)]
    pub fn is_yuv420(&self) -> bool {
        *self == CAM_CONV_YUV_MODE::Yuv420
    }
    #[doc = "YUV411 format."]
    #[inline(always)]
    pub fn is_yuv411(&self) -> bool {
        *self == CAM_CONV_YUV_MODE::Yuv411
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CAM_CONV_YUV_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "YUV422 format."]
    #[inline(always)]
    pub fn yuv422(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_YUV_MODE::Yuv422)
    }
    #[doc = "YUV420 format."]
    #[inline(always)]
    pub fn yuv420(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_YUV_MODE::Yuv420)
    }
    #[doc = "YUV411 format."]
    #[inline(always)]
    pub fn yuv411(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_YUV_MODE::Yuv411)
    }
}
#[doc = "0: BT601. 1: BT709.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CAM_CONV_PROTOCOL_MODE {
    #[doc = "0: BT.601 conversion standard."]
    Bt601 = 0,
    #[doc = "1: BT.709 conversion standard."]
    Bt709 = 1,
}
impl From<CAM_CONV_PROTOCOL_MODE> for bool {
    #[inline(always)]
    fn from(variant: CAM_CONV_PROTOCOL_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CAM_CONV_PROTOCOL_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CAM_CONV_PROTOCOL_MODE {
        match self.bits {
            false => CAM_CONV_PROTOCOL_MODE::Bt601,
            true => CAM_CONV_PROTOCOL_MODE::Bt709,
        }
    }
    #[doc = "BT.601 conversion standard."]
    #[inline(always)]
    pub fn is_bt601(&self) -> bool {
        *self == CAM_CONV_PROTOCOL_MODE::Bt601
    }
    #[doc = "BT.709 conversion standard."]
    #[inline(always)]
    pub fn is_bt709(&self) -> bool {
        *self == CAM_CONV_PROTOCOL_MODE::Bt709
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CAM_CONV_PROTOCOL_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "BT.601 conversion standard."]
    #[inline(always)]
    pub fn bt601(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_PROTOCOL_MODE::Bt601)
    }
    #[doc = "BT.709 conversion standard."]
    #[inline(always)]
    pub fn bt709(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_PROTOCOL_MODE::Bt709)
    }
}
#[doc = "Configure color range for output data. 0: limited color range. 1: full color range.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum COLOR_RANGE {
    #[doc = "0: Limited color range."]
    Limited = 0,
    #[doc = "1: Full color range."]
    Full    = 1,
}
impl From<COLOR_RANGE> for bool {
    #[inline(always)]
    fn from(variant: COLOR_RANGE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<COLOR_RANGE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> COLOR_RANGE {
        match self.bits {
            false => COLOR_RANGE::Limited,
            true => COLOR_RANGE::Full,
        }
    }
    #[doc = "Limited color range."]
    #[inline(always)]
    pub fn is_limited(&self) -> bool {
        *self == COLOR_RANGE::Limited
    }
    #[doc = "Full color range."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == COLOR_RANGE::Full
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, COLOR_RANGE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Limited color range."]
    #[inline(always)]
    pub fn limited(self) -> &'a mut REG::W {
        self.variant(COLOR_RANGE::Limited)
    }
    #[doc = "Full color range."]
    #[inline(always)]
    pub fn full(self) -> &'a mut REG::W {
        self.variant(COLOR_RANGE::Full)
    }
}
#[doc = "0: 16-bit mode. 1: 8-bit mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CAM_CONV_MODE_8BITS_ON {
    #[doc = "0: 16-bit data mode."]
    Bits16 = 0,
    #[doc = "1: 8-bit data mode."]
    Bits8  = 1,
}
impl From<CAM_CONV_MODE_8BITS_ON> for bool {
    #[inline(always)]
    fn from(variant: CAM_CONV_MODE_8BITS_ON) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CAM_CONV_MODE_8BITS_ON> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CAM_CONV_MODE_8BITS_ON {
        match self.bits {
            false => CAM_CONV_MODE_8BITS_ON::Bits16,
            true => CAM_CONV_MODE_8BITS_ON::Bits8,
        }
    }
    #[doc = "16-bit data mode."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == CAM_CONV_MODE_8BITS_ON::Bits16
    }
    #[doc = "8-bit data mode."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == CAM_CONV_MODE_8BITS_ON::Bits8
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CAM_CONV_MODE_8BITS_ON>
where
    REG: crate::RegisterSpec,
{
    #[doc = "16-bit data mode."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_MODE_8BITS_ON::Bits16)
    }
    #[doc = "8-bit data mode."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_MODE_8BITS_ON::Bits8)
    }
}
#[doc = "0: converted to RGB format. 1: converted to YUV format.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CAM_CONV_TRANS_MODE {
    #[doc = "0: Convert to RGB format."]
    Rgb = 0,
    #[doc = "1: Convert to YUV format."]
    Yuv = 1,
}
impl From<CAM_CONV_TRANS_MODE> for bool {
    #[inline(always)]
    fn from(variant: CAM_CONV_TRANS_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CAM_CONV_TRANS_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CAM_CONV_TRANS_MODE {
        match self.bits {
            false => CAM_CONV_TRANS_MODE::Rgb,
            true => CAM_CONV_TRANS_MODE::Yuv,
        }
    }
    #[doc = "Convert to RGB format."]
    #[inline(always)]
    pub fn is_rgb(&self) -> bool {
        *self == CAM_CONV_TRANS_MODE::Rgb
    }
    #[doc = "Convert to YUV format."]
    #[inline(always)]
    pub fn is_yuv(&self) -> bool {
        *self == CAM_CONV_TRANS_MODE::Yuv
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CAM_CONV_TRANS_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Convert to RGB format."]
    #[inline(always)]
    pub fn rgb(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_TRANS_MODE::Rgb)
    }
    #[doc = "Convert to YUV format."]
    #[inline(always)]
    pub fn yuv(self) -> &'a mut REG::W {
        self.variant(CAM_CONV_TRANS_MODE::Yuv)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 21 - Swap every two 8-bit input data. 1: Enabled. 0: Disabled."]
    #[inline(always)]
    pub fn cam_conv_8bits_data_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23 - In YUV-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format. 3: disabled. To enable YUV-to-YUV mode, LCD_CAM_CAM_CONV_TRANS_MODE must be set to 1."]
    #[inline(always)]
    pub fn cam_conv_yuv2yuv_mode(&self) -> crate::FieldReader<CAM_CONV_YUV2YUV_MODE> {
        <crate::FieldReader<CAM_CONV_YUV2YUV_MODE>>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - In YUV-to-YUV mode and YUV-to-RGB mode, LCD_CAM_CAM_CONV_YUV_MODE decides the YUV mode of input data. 0: input data is in YUV422 format. 1: input data is in YUV420 format. 2: input data is in YUV411 format. In RGB-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format."]
    #[inline(always)]
    pub fn cam_conv_yuv_mode(&self) -> crate::FieldReader<CAM_CONV_YUV_MODE> {
        <crate::FieldReader<CAM_CONV_YUV_MODE>>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - 0: BT601. 1: BT709."]
    #[inline(always)]
    pub fn cam_conv_protocol_mode(&self) -> crate::BitReader<CAM_CONV_PROTOCOL_MODE> {
        <crate::BitReader<CAM_CONV_PROTOCOL_MODE>>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Configure color range for output data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn cam_conv_data_out_mode(&self) -> crate::BitReader<COLOR_RANGE> {
        <crate::BitReader<COLOR_RANGE>>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configure color range for input data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn cam_conv_data_in_mode(&self) -> crate::BitReader<COLOR_RANGE> {
        <crate::BitReader<COLOR_RANGE>>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - 0: 16-bit mode. 1: 8-bit mode."]
    #[inline(always)]
    pub fn cam_conv_mode_8bits_on(&self) -> crate::BitReader<CAM_CONV_MODE_8BITS_ON> {
        <crate::BitReader<CAM_CONV_MODE_8BITS_ON>>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 0: converted to RGB format. 1: converted to YUV format."]
    #[inline(always)]
    pub fn cam_conv_trans_mode(&self) -> crate::BitReader<CAM_CONV_TRANS_MODE> {
        <crate::BitReader<CAM_CONV_TRANS_MODE>>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 0: Bypass converter. 1: Enable converter."]
    #[inline(always)]
    pub fn cam_conv_enable(&self) -> crate::BitReader {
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
    #[doc = "Bit 21 - Swap every two 8-bit input data. 1: Enabled. 0: Disabled."]
    #[inline(always)]
    pub fn cam_conv_8bits_data_inv(&mut self) -> crate::BitWriter<'_, CAM_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, CAM_RGB_YUV_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:23 - In YUV-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format. 3: disabled. To enable YUV-to-YUV mode, LCD_CAM_CAM_CONV_TRANS_MODE must be set to 1."]
    #[inline(always)]
    pub fn cam_conv_yuv2yuv_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, CAM_RGB_YUV_SPEC, 2, CAM_CONV_YUV2YUV_MODE, crate::Safe> {
        <crate::FieldWriter<'_, CAM_RGB_YUV_SPEC, 2, CAM_CONV_YUV2YUV_MODE, crate::Safe>>::new(
            self, 22,
        )
    }
    #[doc = "Bits 24:25 - In YUV-to-YUV mode and YUV-to-RGB mode, LCD_CAM_CAM_CONV_YUV_MODE decides the YUV mode of input data. 0: input data is in YUV422 format. 1: input data is in YUV420 format. 2: input data is in YUV411 format. In RGB-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format."]
    #[inline(always)]
    pub fn cam_conv_yuv_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, CAM_RGB_YUV_SPEC, 2, CAM_CONV_YUV_MODE> {
        <crate::FieldWriter<'_, CAM_RGB_YUV_SPEC, 2, CAM_CONV_YUV_MODE>>::new(self, 24)
    }
    #[doc = "Bit 26 - 0: BT601. 1: BT709."]
    #[inline(always)]
    pub fn cam_conv_protocol_mode(
        &mut self,
    ) -> crate::BitWriter<'_, CAM_RGB_YUV_SPEC, CAM_CONV_PROTOCOL_MODE> {
        <crate::BitWriter<'_, CAM_RGB_YUV_SPEC, CAM_CONV_PROTOCOL_MODE>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configure color range for output data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn cam_conv_data_out_mode(
        &mut self,
    ) -> crate::BitWriter<'_, CAM_RGB_YUV_SPEC, COLOR_RANGE> {
        <crate::BitWriter<'_, CAM_RGB_YUV_SPEC, COLOR_RANGE>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configure color range for input data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn cam_conv_data_in_mode(&mut self) -> crate::BitWriter<'_, CAM_RGB_YUV_SPEC, COLOR_RANGE> {
        <crate::BitWriter<'_, CAM_RGB_YUV_SPEC, COLOR_RANGE>>::new(self, 28)
    }
    #[doc = "Bit 29 - 0: 16-bit mode. 1: 8-bit mode."]
    #[inline(always)]
    pub fn cam_conv_mode_8bits_on(
        &mut self,
    ) -> crate::BitWriter<'_, CAM_RGB_YUV_SPEC, CAM_CONV_MODE_8BITS_ON> {
        <crate::BitWriter<'_, CAM_RGB_YUV_SPEC, CAM_CONV_MODE_8BITS_ON>>::new(self, 29)
    }
    #[doc = "Bit 30 - 0: converted to RGB format. 1: converted to YUV format."]
    #[inline(always)]
    pub fn cam_conv_trans_mode(
        &mut self,
    ) -> crate::BitWriter<'_, CAM_RGB_YUV_SPEC, CAM_CONV_TRANS_MODE> {
        <crate::BitWriter<'_, CAM_RGB_YUV_SPEC, CAM_CONV_TRANS_MODE>>::new(self, 30)
    }
    #[doc = "Bit 31 - 0: Bypass converter. 1: Enable converter."]
    #[inline(always)]
    pub fn cam_conv_enable(&mut self) -> crate::BitWriter<'_, CAM_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, CAM_RGB_YUV_SPEC>>::new(self, 31)
    }
}
#[doc = "`CAM_RGB_YUV` register"]
pub struct CAM_RGB_YUV_SPEC;
unsafe impl crate::RegisterSpec for CAM_RGB_YUV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
