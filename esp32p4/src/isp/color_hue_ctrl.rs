#[doc = "Register `COLOR_HUE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COLOR_HUE_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures the color hue angle most bit"]
    #[inline(always)]
    pub fn color_hue_h(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the color hue angle most bit"]
    #[inline(always)]
    pub fn color_hue_h(&mut self) -> crate::BitWriter<'_, COLOR_HUE_CTRL_SPEC> {
        <crate::BitWriter<'_, COLOR_HUE_CTRL_SPEC>>::new(self, 0)
    }
}
#[doc = "`COLOR_HUE_CTRL` register"]
pub struct COLOR_HUE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for COLOR_HUE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
