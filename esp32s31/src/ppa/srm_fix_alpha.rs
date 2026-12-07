#[doc = "Register `SRM_FIX_ALPHA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRM_FIX_ALPHA` writer"]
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
    #[doc = "Bits 0:7 - The value would replace the alpha value in received pixel for Scaling and Rotating engine when PPA_SRM_RX_ALPHA_CONF_EN is enabled."]
    #[inline(always)]
    pub fn srm_rx_fix_alpha(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:9 - Alpha mode. 0/3: not replace alpha. 1: replace alpha with PPA_SRM_FIX_ALPHA. 2: Original alpha multiply with PPA_SRM_FIX_ALPHA/256."]
    #[inline(always)]
    pub fn srm_rx_alpha_mod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Set this bit to invert the original alpha value. When RX color mode is RGB565/RGB88. The original alpha value is 255."]
    #[inline(always)]
    pub fn srm_rx_alpha_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - The value would replace the alpha value in received pixel for Scaling and Rotating engine when PPA_SRM_RX_ALPHA_CONF_EN is enabled."]
    #[inline(always)]
    pub fn srm_rx_fix_alpha(&mut self) -> crate::FieldWriter<'_, SRM_FIX_ALPHA_SPEC, 8> {
        <crate::FieldWriter<'_, SRM_FIX_ALPHA_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:9 - Alpha mode. 0/3: not replace alpha. 1: replace alpha with PPA_SRM_FIX_ALPHA. 2: Original alpha multiply with PPA_SRM_FIX_ALPHA/256."]
    #[inline(always)]
    pub fn srm_rx_alpha_mod(&mut self) -> crate::FieldWriter<'_, SRM_FIX_ALPHA_SPEC, 2> {
        <crate::FieldWriter<'_, SRM_FIX_ALPHA_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bit 10 - Set this bit to invert the original alpha value. When RX color mode is RGB565/RGB88. The original alpha value is 255."]
    #[inline(always)]
    pub fn srm_rx_alpha_inv(&mut self) -> crate::BitWriter<'_, SRM_FIX_ALPHA_SPEC> {
        <crate::BitWriter<'_, SRM_FIX_ALPHA_SPEC>>::new(self, 10)
    }
}
#[doc = "`SRM_FIX_ALPHA` register"]
pub struct SRM_FIX_ALPHA_SPEC;
unsafe impl crate::RegisterSpec for SRM_FIX_ALPHA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x80;
}
