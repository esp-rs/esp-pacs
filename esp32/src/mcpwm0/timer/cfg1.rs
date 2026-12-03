#[doc = "Register `CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CFG1` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn start(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn mod_(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn start(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 3> {
        <crate::FieldWriter<'_, CFG1_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn mod_(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 2> {
        <crate::FieldWriter<'_, CFG1_SPEC, 2>>::new(self, 3)
    }
}
#[doc = "`CFG1` register"]
pub struct CFG1_SPEC;
unsafe impl crate::RegisterSpec for CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
