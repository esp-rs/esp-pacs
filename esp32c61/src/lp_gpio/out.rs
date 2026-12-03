#[doc = "Register `OUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT` writer"]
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
    #[doc = "Bits 0:6 - Configures the output value of LP_GPIO0 ~ 6 output in simple LP_GPIO output mode.\\\\ 0: Low level\\\\ 1: High level\\\\ The value of bit0 ~ bit6 correspond to the output value of LP_GPIO0 ~ LP_GPIO6 respectively. Bit7 ~ bit31 are invalid.\\\\"]
    #[inline(always)]
    pub fn data_orig(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Configures the output value of LP_GPIO0 ~ 6 output in simple LP_GPIO output mode.\\\\ 0: Low level\\\\ 1: High level\\\\ The value of bit0 ~ bit6 correspond to the output value of LP_GPIO0 ~ LP_GPIO6 respectively. Bit7 ~ bit31 are invalid.\\\\"]
    #[inline(always)]
    pub fn data_orig(&mut self) -> crate::FieldWriter<'_, OUT_SPEC, 7> {
        <crate::FieldWriter<'_, OUT_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`OUT` register"]
pub struct OUT_SPEC;
unsafe impl crate::RegisterSpec for OUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
