#[doc = "Register `CONDITION_KEY0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONDITION_KEY0` writer"]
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
    #[doc = "Bits 0:31 - condition key"]
    #[inline(always)]
    pub fn condition_key0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - condition key"]
    #[inline(always)]
    pub fn condition_key0(&mut self) -> crate::FieldWriter<'_, CONDITION_KEY0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, CONDITION_KEY0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`CONDITION_KEY0` register"]
pub struct CONDITION_KEY0_SPEC;
unsafe impl crate::RegisterSpec for CONDITION_KEY0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
