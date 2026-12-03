#[doc = "Register `FRAME_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FRAME_CFG` writer"]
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
    #[doc = "Bits 0:11 - this field configures input image size in y-direction, image row number - 1"]
    #[inline(always)]
    pub fn vadr_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - this field configures input image size in x-direction, image line number - 1"]
    #[inline(always)]
    pub fn hadr_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bits 27:28 - this field configures the bayer mode of input pixel. 00 : BG/GR 01 : GB/RG 10 : GR/BG 11 : RG/GB"]
    #[inline(always)]
    pub fn bayer_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - this bit configures the line end packet exist or not. 0: not exist, 1: exist"]
    #[inline(always)]
    pub fn hsync_start_exist(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - this bit configures the line start packet exist or not. 0: not exist, 1: exist"]
    #[inline(always)]
    pub fn hsync_end_exist(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - this field configures input image size in y-direction, image row number - 1"]
    #[inline(always)]
    pub fn vadr_num(&mut self) -> crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - this field configures input image size in x-direction, image line number - 1"]
    #[inline(always)]
    pub fn hadr_num(&mut self) -> crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16>>::new(self, 12)
    }
    #[doc = "Bits 27:28 - this field configures the bayer mode of input pixel. 00 : BG/GR 01 : GB/RG 10 : GR/BG 11 : RG/GB"]
    #[inline(always)]
    pub fn bayer_mode(&mut self) -> crate::FieldWriter<'_, FRAME_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, FRAME_CFG_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bit 29 - this bit configures the line end packet exist or not. 0: not exist, 1: exist"]
    #[inline(always)]
    pub fn hsync_start_exist(&mut self) -> crate::BitWriter<'_, FRAME_CFG_SPEC> {
        <crate::BitWriter<'_, FRAME_CFG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - this bit configures the line start packet exist or not. 0: not exist, 1: exist"]
    #[inline(always)]
    pub fn hsync_end_exist(&mut self) -> crate::BitWriter<'_, FRAME_CFG_SPEC> {
        <crate::BitWriter<'_, FRAME_CFG_SPEC>>::new(self, 30)
    }
}
#[doc = "`FRAME_CFG` register"]
pub struct FRAME_CFG_SPEC;
unsafe impl crate::RegisterSpec for FRAME_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x601e_01e0;
}
