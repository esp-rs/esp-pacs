#[doc = "Register `COLOR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COLOR_CTRL` writer"]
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
    #[doc = "Bits 0:7 - this field configures the color saturation value"]
    #[inline(always)]
    pub fn color_saturation(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures the color hue angle"]
    #[inline(always)]
    pub fn color_hue(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures the color contrast value"]
    #[inline(always)]
    pub fn color_contrast(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures the color brightness value, signed 2's complement"]
    #[inline(always)]
    pub fn color_brightness(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this field configures the color saturation value"]
    #[inline(always)]
    pub fn color_saturation(&mut self) -> crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures the color hue angle"]
    #[inline(always)]
    pub fn color_hue(&mut self) -> crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures the color contrast value"]
    #[inline(always)]
    pub fn color_contrast(&mut self) -> crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures the color brightness value, signed 2's complement"]
    #[inline(always)]
    pub fn color_brightness(&mut self) -> crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, COLOR_CTRL_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`COLOR_CTRL` register"]
pub struct COLOR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for COLOR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0080_0080;
}
