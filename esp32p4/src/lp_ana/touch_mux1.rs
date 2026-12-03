#[doc = "Register `TOUCH_MUX1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_MUX1` writer"]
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
    #[doc = "Bits 0:14 - need_des"]
    #[inline(always)]
    pub fn touch_start(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 15:29 - need_des"]
    #[inline(always)]
    pub fn touch_xpd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 15) & 0x7fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:14 - need_des"]
    #[inline(always)]
    pub fn touch_start(&mut self) -> crate::FieldWriter<'_, TOUCH_MUX1_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_MUX1_SPEC, 15, u16>>::new(self, 0)
    }
    #[doc = "Bits 15:29 - need_des"]
    #[inline(always)]
    pub fn touch_xpd(&mut self) -> crate::FieldWriter<'_, TOUCH_MUX1_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_MUX1_SPEC, 15, u16>>::new(self, 15)
    }
}
#[doc = "`TOUCH_MUX1` register"]
pub struct TOUCH_MUX1_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_MUX1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
