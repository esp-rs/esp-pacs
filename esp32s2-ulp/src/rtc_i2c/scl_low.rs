#[doc = "Register `SCL_LOW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_LOW` writer"]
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
    #[doc = "Bits 0:19 - This register is used to configure how many clock cycles SCL remains low."]
    #[inline(always)]
    pub fn period(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - This register is used to configure how many clock cycles SCL remains low."]
    #[inline(always)]
    pub fn period(&mut self) -> crate::FieldWriter<'_, SCL_LOW_SPEC, 20, u32> {
        <crate::FieldWriter<'_, SCL_LOW_SPEC, 20, u32>>::new(self, 0)
    }
}
#[doc = "`SCL_LOW` register"]
pub struct SCL_LOW_SPEC;
unsafe impl crate::RegisterSpec for SCL_LOW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
