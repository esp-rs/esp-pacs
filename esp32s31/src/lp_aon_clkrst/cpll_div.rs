#[doc = "Register `CPLL_DIV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPLL_DIV` writer"]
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
    #[doc = "Bits 0:3 - cpll ref div value"]
    #[inline(always)]
    pub fn cpll_ref_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:11 - cpll fb div value"]
    #[inline(always)]
    pub fn cpll_fb_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - cpll ref div value"]
    #[inline(always)]
    pub fn cpll_ref_div(&mut self) -> crate::FieldWriter<'_, CPLL_DIV_SPEC, 4> {
        <crate::FieldWriter<'_, CPLL_DIV_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:11 - cpll fb div value"]
    #[inline(always)]
    pub fn cpll_fb_div(&mut self) -> crate::FieldWriter<'_, CPLL_DIV_SPEC, 8> {
        <crate::FieldWriter<'_, CPLL_DIV_SPEC, 8>>::new(self, 4)
    }
}
#[doc = "`CPLL_DIV` register"]
pub struct CPLL_DIV_SPEC;
unsafe impl crate::RegisterSpec for CPLL_DIV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xf2;
}
