#[doc = "Register `CLOCK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLOCK` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn clkcnt_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn clkcnt_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:17"]
    #[inline(always)]
    pub fn clkcnt_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x3f) as u8)
    }
    #[doc = "Bits 18:21"]
    #[inline(always)]
    pub fn clkdiv_pre(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn clk_equ_sysclk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn clkcnt_l(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn clkcnt_h(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:17"]
    #[inline(always)]
    pub fn clkcnt_n(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 6>>::new(self, 12)
    }
    #[doc = "Bits 18:21"]
    #[inline(always)]
    pub fn clkdiv_pre(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 4> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 4>>::new(self, 18)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn clk_equ_sysclk(&mut self) -> crate::BitWriter<'_, CLOCK_SPEC> {
        <crate::BitWriter<'_, CLOCK_SPEC>>::new(self, 31)
    }
}
#[doc = "`CLOCK` register"]
pub struct CLOCK_SPEC;
unsafe impl crate::RegisterSpec for CLOCK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_3043;
}
