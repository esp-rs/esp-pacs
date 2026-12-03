#[doc = "Register `SHARP_FILTER0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SHARP_FILTER0` writer"]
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
    #[doc = "Bits 0:4 - this field configures unsharp masking(usm) filter coefficient"]
    #[inline(always)]
    pub fn sharp_filter_coe00(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - this field configures usm filter coefficient"]
    #[inline(always)]
    pub fn sharp_filter_coe01(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14 - this field configures usm filter coefficient"]
    #[inline(always)]
    pub fn sharp_filter_coe02(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - this field configures unsharp masking(usm) filter coefficient"]
    #[inline(always)]
    pub fn sharp_filter_coe00(&mut self) -> crate::FieldWriter<'_, SHARP_FILTER0_SPEC, 5> {
        <crate::FieldWriter<'_, SHARP_FILTER0_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - this field configures usm filter coefficient"]
    #[inline(always)]
    pub fn sharp_filter_coe01(&mut self) -> crate::FieldWriter<'_, SHARP_FILTER0_SPEC, 5> {
        <crate::FieldWriter<'_, SHARP_FILTER0_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bits 10:14 - this field configures usm filter coefficient"]
    #[inline(always)]
    pub fn sharp_filter_coe02(&mut self) -> crate::FieldWriter<'_, SHARP_FILTER0_SPEC, 5> {
        <crate::FieldWriter<'_, SHARP_FILTER0_SPEC, 5>>::new(self, 10)
    }
}
#[doc = "`SHARP_FILTER0` register"]
pub struct SHARP_FILTER0_SPEC;
unsafe impl crate::RegisterSpec for SHARP_FILTER0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0441;
}
