#[doc = "Register `ENABLE1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENABLE1` writer"]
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
    #[doc = "Bits 0:2 - GPIO output enable register for GPIO32-34"]
    #[inline(always)]
    pub fn data(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:2 - GPIO output enable register for GPIO32-34"]
    #[inline(always)]
    pub fn data(&mut self) -> crate::FieldWriter<'_, ENABLE1_SPEC, 3> {
        <crate::FieldWriter<'_, ENABLE1_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`ENABLE1` register"]
pub struct ENABLE1_SPEC;
unsafe impl crate::RegisterSpec for ENABLE1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
