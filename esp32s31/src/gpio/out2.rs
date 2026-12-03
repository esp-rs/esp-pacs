#[doc = "Register `OUT2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT2` writer"]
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
    #[doc = "Bits 0:2 - Configures the output value of GPIO64 ~ 66 output in simple GPIO output mode.\\\\ 0: Low level\\\\ 1: High level\\\\ The value of bit64 ~ bit66 correspond to the output value of GPIO64 ~ GPIO66 respectively. Bitxx ~ bitxx is invalid.\\\\"]
    #[inline(always)]
    pub fn data_orig(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the output value of GPIO64 ~ 66 output in simple GPIO output mode.\\\\ 0: Low level\\\\ 1: High level\\\\ The value of bit64 ~ bit66 correspond to the output value of GPIO64 ~ GPIO66 respectively. Bitxx ~ bitxx is invalid.\\\\"]
    #[inline(always)]
    pub fn data_orig(&mut self) -> crate::FieldWriter<'_, OUT2_SPEC, 3> {
        <crate::FieldWriter<'_, OUT2_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`OUT2` register"]
pub struct OUT2_SPEC;
unsafe impl crate::RegisterSpec for OUT2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
