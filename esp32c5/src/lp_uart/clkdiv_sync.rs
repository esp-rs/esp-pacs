#[doc = "Register `CLKDIV_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLKDIV_SYNC` writer"]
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
    #[doc = "Bits 0:11 - Configures the integral part of the divisor for baud rate generation."]
    #[inline(always)]
    pub fn clkdiv(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 20:23 - Configures the fractional part of the divisor for baud rate generation."]
    #[inline(always)]
    pub fn clkdiv_frag(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:11 - Configures the integral part of the divisor for baud rate generation."]
    #[inline(always)]
    pub fn clkdiv(&mut self) -> crate::FieldWriter<'_, CLKDIV_SYNC_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CLKDIV_SYNC_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 20:23 - Configures the fractional part of the divisor for baud rate generation."]
    #[inline(always)]
    pub fn clkdiv_frag(&mut self) -> crate::FieldWriter<'_, CLKDIV_SYNC_SPEC, 4> {
        <crate::FieldWriter<'_, CLKDIV_SYNC_SPEC, 4>>::new(self, 20)
    }
}
#[doc = "`CLKDIV_SYNC` register"]
pub struct CLKDIV_SYNC_SPEC;
unsafe impl crate::RegisterSpec for CLKDIV_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02b6;
}
