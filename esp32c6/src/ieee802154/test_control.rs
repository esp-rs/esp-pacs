#[doc = "Register `TEST_CONTROL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TEST_CONTROL` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn wrong_crc(&self) -> crate::BitReader {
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn wrong_crc(&mut self) -> crate::BitWriter<'_, TEST_CONTROL_SPEC> {
        <crate::BitWriter<'_, TEST_CONTROL_SPEC>>::new(self, 0)
    }
}
#[doc = "`TEST_CONTROL` register"]
pub struct TEST_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for TEST_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
