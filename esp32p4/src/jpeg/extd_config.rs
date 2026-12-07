#[doc = "Register `EXTD_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXTD_CONFIG` writer"]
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
    #[doc = "Bit 0 - Configure whether to extend picture's color space\\\\0:disable\\\\1:enable"]
    #[inline(always)]
    pub fn extd_color_space_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configure extended picture's color space. Valid when JPEG_EXTD_COLOR_SPACE_EN configured to 1\\\\0:yuv444\\\\1:yuv420"]
    #[inline(always)]
    pub fn extd_color_space(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configure whether to extend picture's color space\\\\0:disable\\\\1:enable"]
    #[inline(always)]
    pub fn extd_color_space_en(&mut self) -> crate::BitWriter<'_, EXTD_CONFIG_SPEC> {
        <crate::BitWriter<'_, EXTD_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configure extended picture's color space. Valid when JPEG_EXTD_COLOR_SPACE_EN configured to 1\\\\0:yuv444\\\\1:yuv420"]
    #[inline(always)]
    pub fn extd_color_space(&mut self) -> crate::BitWriter<'_, EXTD_CONFIG_SPEC> {
        <crate::BitWriter<'_, EXTD_CONFIG_SPEC>>::new(self, 1)
    }
}
#[doc = "`EXTD_CONFIG` register"]
pub struct EXTD_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for EXTD_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
