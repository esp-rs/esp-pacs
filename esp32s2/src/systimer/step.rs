#[doc = "Register `STEP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `STEP` writer"]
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
    #[doc = "Bits 0:9 - Set system timer increment step when using XTAL_CLK."]
    #[inline(always)]
    pub fn xtal_step(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - Set system timer increment step when using PLL_CLK"]
    #[inline(always)]
    pub fn pll_step(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Set system timer increment step when using XTAL_CLK."]
    #[inline(always)]
    pub fn xtal_step(&mut self) -> crate::FieldWriter<'_, STEP_SPEC, 10, u16> {
        <crate::FieldWriter<'_, STEP_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - Set system timer increment step when using PLL_CLK"]
    #[inline(always)]
    pub fn pll_step(&mut self) -> crate::FieldWriter<'_, STEP_SPEC, 10, u16> {
        <crate::FieldWriter<'_, STEP_SPEC, 10, u16>>::new(self, 10)
    }
}
#[doc = "`STEP` register"]
pub struct STEP_SPEC;
unsafe impl crate::RegisterSpec for STEP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0450;
}
