#[doc = "Register `ENABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENABLE` writer"]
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
    #[doc = "Bits 0:6 - Configures whether or not to enable the output of LP_GPIO0 ~ LP_GPIO6.\\\\ 0: Not enable\\\\ 1: Enable\\\\ Bit0 ~ bit6 are corresponding to LP_GPIO0 ~ LP_GPIO6. Bit7 ~ bit31 are invalid.\\\\"]
    #[inline(always)]
    pub fn data(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:6 - Configures whether or not to enable the output of LP_GPIO0 ~ LP_GPIO6.\\\\ 0: Not enable\\\\ 1: Enable\\\\ Bit0 ~ bit6 are corresponding to LP_GPIO0 ~ LP_GPIO6. Bit7 ~ bit31 are invalid.\\\\"]
    #[inline(always)]
    pub fn data(&mut self) -> crate::FieldWriter<'_, ENABLE_SPEC, 7> {
        <crate::FieldWriter<'_, ENABLE_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`ENABLE` register"]
pub struct ENABLE_SPEC;
unsafe impl crate::RegisterSpec for ENABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
