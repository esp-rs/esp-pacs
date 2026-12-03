#[doc = "Register `REGION_FILTER_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGION_FILTER_EN` writer"]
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
    #[doc = "Bits 0:15 - Configure bit 0 (0-15) to enable region 0.\\\\ 0: disable \\\\ 1: enable \\\\"]
    #[inline(always)]
    pub fn region_filter_en(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configure bit 0 (0-15) to enable region 0.\\\\ 0: disable \\\\ 1: enable \\\\"]
    #[inline(always)]
    pub fn region_filter_en(&mut self) -> crate::FieldWriter<'_, REGION_FILTER_EN_SPEC, 16, u16> {
        <crate::FieldWriter<'_, REGION_FILTER_EN_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`REGION_FILTER_EN` register"]
pub struct REGION_FILTER_EN_SPEC;
unsafe impl crate::RegisterSpec for REGION_FILTER_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
