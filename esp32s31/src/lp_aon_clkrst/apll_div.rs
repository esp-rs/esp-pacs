#[doc = "Register `APLL_DIV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APLL_DIV` writer"]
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
    #[doc = "Bits 0:2 - apll ref div value"]
    #[inline(always)]
    pub fn apll_ref_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:7 - apll out div value"]
    #[inline(always)]
    pub fn apll_out_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - apll ref div value"]
    #[inline(always)]
    pub fn apll_ref_div(&mut self) -> crate::FieldWriter<'_, APLL_DIV_SPEC, 3> {
        <crate::FieldWriter<'_, APLL_DIV_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:7 - apll out div value"]
    #[inline(always)]
    pub fn apll_out_div(&mut self) -> crate::FieldWriter<'_, APLL_DIV_SPEC, 5> {
        <crate::FieldWriter<'_, APLL_DIV_SPEC, 5>>::new(self, 3)
    }
}
#[doc = "`APLL_DIV` register"]
pub struct APLL_DIV_SPEC;
unsafe impl crate::RegisterSpec for APLL_DIV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x85;
}
