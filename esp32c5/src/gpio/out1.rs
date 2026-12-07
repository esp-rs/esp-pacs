#[doc = "Register `OUT1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT1` writer"]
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
    #[doc = "Bit 0 - Configures the output value of GPIO32 ~ 32 output in simple GPIO output mode.\\\\ 0: Low level\\\\ 1: High level\\\\ The value of bit32 ~ bit32 correspond to the output value of GPIO32 ~ GPIO32 respectively. Bitxx ~ bitxx is invalid.\\\\"]
    #[inline(always)]
    pub fn data_orig(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the output value of GPIO32 ~ 32 output in simple GPIO output mode.\\\\ 0: Low level\\\\ 1: High level\\\\ The value of bit32 ~ bit32 correspond to the output value of GPIO32 ~ GPIO32 respectively. Bitxx ~ bitxx is invalid.\\\\"]
    #[inline(always)]
    pub fn data_orig(&mut self) -> crate::BitWriter<'_, OUT1_SPEC> {
        <crate::BitWriter<'_, OUT1_SPEC>>::new(self, 0)
    }
}
#[doc = "`OUT1` register"]
pub struct OUT1_SPEC;
unsafe impl crate::RegisterSpec for OUT1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
