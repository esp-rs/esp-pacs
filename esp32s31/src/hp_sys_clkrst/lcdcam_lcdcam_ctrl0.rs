#[doc = "Register `LCDCAM_LCDCAM_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCDCAM_LCDCAM_CTRL0` writer"]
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
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:10 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
    #[doc = "Bits 11:18 - need_des"]
    #[inline(always)]
    pub fn clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0xff) as u8)
    }
    #[doc = "Bits 19:26 - need_des"]
    #[inline(always)]
    pub fn clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&mut self) -> crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC> {
        <crate::BitWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:10 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&mut self) -> crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 8>>::new(self, 3)
    }
    #[doc = "Bits 11:18 - need_des"]
    #[inline(always)]
    pub fn clk_div_numerator(&mut self) -> crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 8>>::new(self, 11)
    }
    #[doc = "Bits 19:26 - need_des"]
    #[inline(always)]
    pub fn clk_div_denominator(&mut self) -> crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, LCDCAM_LCDCAM_CTRL0_SPEC, 8>>::new(self, 19)
    }
}
#[doc = "`LCDCAM_LCDCAM_CTRL0` register"]
pub struct LCDCAM_LCDCAM_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for LCDCAM_LCDCAM_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
