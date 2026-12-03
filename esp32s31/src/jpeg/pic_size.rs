#[doc = "Register `PIC_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PIC_SIZE` writer"]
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
    #[doc = "Bits 0:15 - configure picture's height. when encode, the max configurable bits is 14, when decode, the max configurable bits is 16"]
    #[inline(always)]
    pub fn va(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - configure picture's width. when encode, the max configurable bits is 14, when decode, the max configurable bits is 16"]
    #[inline(always)]
    pub fn ha(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - configure picture's height. when encode, the max configurable bits is 14, when decode, the max configurable bits is 16"]
    #[inline(always)]
    pub fn va(&mut self) -> crate::FieldWriter<'_, PIC_SIZE_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PIC_SIZE_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - configure picture's width. when encode, the max configurable bits is 14, when decode, the max configurable bits is 16"]
    #[inline(always)]
    pub fn ha(&mut self) -> crate::FieldWriter<'_, PIC_SIZE_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PIC_SIZE_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`PIC_SIZE` register"]
pub struct PIC_SIZE_SPEC;
unsafe impl crate::RegisterSpec for PIC_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0280_01e0;
}
