#[doc = "Register `GEN_VCID` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN_VCID` writer"]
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
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn rx(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 8:9 - NA"]
    #[inline(always)]
    pub fn tear_auto(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 16:17 - NA"]
    #[inline(always)]
    pub fn tx_auto(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn rx(&mut self) -> crate::FieldWriter<'_, GEN_VCID_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_VCID_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 8:9 - NA"]
    #[inline(always)]
    pub fn tear_auto(&mut self) -> crate::FieldWriter<'_, GEN_VCID_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_VCID_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 16:17 - NA"]
    #[inline(always)]
    pub fn tx_auto(&mut self) -> crate::FieldWriter<'_, GEN_VCID_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_VCID_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`GEN_VCID` register"]
pub struct GEN_VCID_SPEC;
unsafe impl crate::RegisterSpec for GEN_VCID_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
