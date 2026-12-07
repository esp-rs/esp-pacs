#[doc = "Register `HPOINT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HPOINT` writer"]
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
    #[doc = "Bits 0:13 - The output value changes to high when the selected timers has reached the value specified by this register."]
    #[inline(always)]
    pub fn hpoint(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - The output value changes to high when the selected timers has reached the value specified by this register."]
    #[inline(always)]
    pub fn hpoint(&mut self) -> crate::FieldWriter<'_, HPOINT_SPEC, 14, u16> {
        <crate::FieldWriter<'_, HPOINT_SPEC, 14, u16>>::new(self, 0)
    }
}
#[doc = "`HPOINT` register"]
pub struct HPOINT_SPEC;
unsafe impl crate::RegisterSpec for HPOINT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
