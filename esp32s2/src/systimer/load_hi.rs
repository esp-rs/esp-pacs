#[doc = "Register `LOAD_HI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOAD_HI` writer"]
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
    #[doc = "Bits 0:31 - The value to be loaded into system timer, high 32 bits."]
    #[inline(always)]
    pub fn load_hi(&self) -> crate::FieldReader<u32> {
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
    #[doc = r" Writes raw bits to the register."]
    #[inline(always)]
    pub fn set(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - The value to be loaded into system timer, high 32 bits."]
    #[inline(always)]
    pub fn load_hi(&mut self) -> crate::FieldWriter<'_, LOAD_HI_SPEC, 32, u32, crate::Safe> {
        <crate::FieldWriter<'_, LOAD_HI_SPEC, 32, u32, crate::Safe>>::new(self, 0)
    }
}
#[doc = "`LOAD_HI` register"]
pub struct LOAD_HI_SPEC;
unsafe impl crate::RegisterSpec for LOAD_HI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
