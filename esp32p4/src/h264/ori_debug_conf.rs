#[doc = "Register `ORI_DEBUG_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ORI_DEBUG_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether to replace original picture pixels.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_ori_data_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:24 - Configures original picture pixels to be replaced. When the original picture color space is RGB, byte0~2 is BGR. When the original picture color space is YUV, byte0~2 is VUY. When the original picture color space is GRAY, byte0 is GRAY."]
    #[inline(always)]
    pub fn dbg_replace_ori_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 1) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to replace original picture pixels.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_ori_data_en(&mut self) -> crate::BitWriter<'_, ORI_DEBUG_CONF_SPEC> {
        <crate::BitWriter<'_, ORI_DEBUG_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:24 - Configures original picture pixels to be replaced. When the original picture color space is RGB, byte0~2 is BGR. When the original picture color space is YUV, byte0~2 is VUY. When the original picture color space is GRAY, byte0 is GRAY."]
    #[inline(always)]
    pub fn dbg_replace_ori_data(&mut self) -> crate::FieldWriter<'_, ORI_DEBUG_CONF_SPEC, 24, u32> {
        <crate::FieldWriter<'_, ORI_DEBUG_CONF_SPEC, 24, u32>>::new(self, 1)
    }
}
#[doc = "`ORI_DEBUG_CONF` register"]
pub struct ORI_DEBUG_CONF_SPEC;
unsafe impl crate::RegisterSpec for ORI_DEBUG_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
