#[doc = "Register `DESTINATION` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DESTINATION` writer"]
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
    #[doc = "Bit 0 - Configures the type of the external memory. Currently, it must be set to 0, as the Manual Encryption block only supports flash encryption. Errors may occur if users write 1. 0: flash. 1: external RAM."]
    #[inline(always)]
    pub fn destination(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures the type of the external memory. Currently, it must be set to 0, as the Manual Encryption block only supports flash encryption. Errors may occur if users write 1. 0: flash. 1: external RAM."]
    #[inline(always)]
    pub fn destination(&mut self) -> crate::BitWriter<'_, DESTINATION_SPEC> {
        <crate::BitWriter<'_, DESTINATION_SPEC>>::new(self, 0)
    }
}
#[doc = "`DESTINATION` register"]
pub struct DESTINATION_SPEC;
unsafe impl crate::RegisterSpec for DESTINATION_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
