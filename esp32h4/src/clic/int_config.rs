#[doc = "Register `INT_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_CONFIG` writer"]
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
    #[doc = "Bit 0 - Hardware vector interrupt implementation flag bit."]
    #[inline(always)]
    pub fn nvbits(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - Machine mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn mnlbits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bits 5:6 - The effective number of bits in the privileged state."]
    #[inline(always)]
    pub fn nmbits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Hardware vector interrupt implementation flag bit."]
    #[inline(always)]
    pub fn nvbits(&mut self) -> crate::BitWriter<'_, INT_CONFIG_SPEC> {
        <crate::BitWriter<'_, INT_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:4 - Machine mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn mnlbits(&mut self) -> crate::FieldWriter<'_, INT_CONFIG_SPEC, 4> {
        <crate::FieldWriter<'_, INT_CONFIG_SPEC, 4>>::new(self, 1)
    }
    #[doc = "Bits 5:6 - The effective number of bits in the privileged state."]
    #[inline(always)]
    pub fn nmbits(&mut self) -> crate::FieldWriter<'_, INT_CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, INT_CONFIG_SPEC, 2>>::new(self, 5)
    }
}
#[doc = "`INT_CONFIG` register"]
pub struct INT_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for INT_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
