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
    #[doc = "Bits 0:3 - Machine mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn mnlbits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - The effective number of bits in the privileged state."]
    #[inline(always)]
    pub fn nmbits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 16:19 - Supervisor mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn snlbits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - User mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn unlbits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Machine mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn mnlbits(&mut self) -> crate::FieldWriter<'_, INT_CONFIG_SPEC, 4> {
        <crate::FieldWriter<'_, INT_CONFIG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:5 - The effective number of bits in the privileged state."]
    #[inline(always)]
    pub fn nmbits(&mut self) -> crate::FieldWriter<'_, INT_CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, INT_CONFIG_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 16:19 - Supervisor mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn snlbits(&mut self) -> crate::FieldWriter<'_, INT_CONFIG_SPEC, 4> {
        <crate::FieldWriter<'_, INT_CONFIG_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 24:27 - User mode interrupt priority effective digits, the maximum value is 8."]
    #[inline(always)]
    pub fn unlbits(&mut self) -> crate::FieldWriter<'_, INT_CONFIG_SPEC, 4> {
        <crate::FieldWriter<'_, INT_CONFIG_SPEC, 4>>::new(self, 24)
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
