#[doc = "Register `CLKDIV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLKDIV` writer"]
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
    #[doc = "Bits 0:19 - The register value is the integer part of the frequency divider's factor."]
    #[inline(always)]
    pub fn clkdiv(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bits 20:23 - The register value is the decimal part of the frequency divider's factor."]
    #[inline(always)]
    pub fn frag(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - The register value is the integer part of the frequency divider's factor."]
    #[inline(always)]
    pub fn clkdiv(&mut self) -> crate::FieldWriter<'_, CLKDIV_SPEC, 20, u32> {
        <crate::FieldWriter<'_, CLKDIV_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bits 20:23 - The register value is the decimal part of the frequency divider's factor."]
    #[inline(always)]
    pub fn frag(&mut self) -> crate::FieldWriter<'_, CLKDIV_SPEC, 4> {
        <crate::FieldWriter<'_, CLKDIV_SPEC, 4>>::new(self, 20)
    }
}
#[doc = "`CLKDIV` register"]
pub struct CLKDIV_SPEC;
unsafe impl crate::RegisterSpec for CLKDIV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02b6;
}
