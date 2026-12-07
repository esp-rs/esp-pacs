#[doc = "Register `FIB_ENABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIB_ENABLE` writer"]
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
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn ana_fib_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn ana_fib_ena(&mut self) -> crate::FieldWriter<'_, FIB_ENABLE_SPEC, 8> {
        <crate::FieldWriter<'_, FIB_ENABLE_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`FIB_ENABLE` register"]
pub struct FIB_ENABLE_SPEC;
unsafe impl crate::RegisterSpec for FIB_ENABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff00_0000;
}
