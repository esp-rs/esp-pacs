#[doc = "Register `WBG_COEF_G` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WBG_COEF_G` writer"]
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
    #[doc = "Bits 0:11 - Configures the white balance green gain"]
    #[inline(always)]
    pub fn wbg_g(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - Configures the white balance green gain"]
    #[inline(always)]
    pub fn wbg_g(&mut self) -> crate::FieldWriter<'_, WBG_COEF_G_SPEC, 12, u16> {
        <crate::FieldWriter<'_, WBG_COEF_G_SPEC, 12, u16>>::new(self, 0)
    }
}
#[doc = "`WBG_COEF_G` register"]
pub struct WBG_COEF_G_SPEC;
unsafe impl crate::RegisterSpec for WBG_COEF_G_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
