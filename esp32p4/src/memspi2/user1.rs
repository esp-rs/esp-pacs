#[doc = "Register `USER1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USER1` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn usr_dummy_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn usr_dbytelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 26:31"]
    #[inline(always)]
    pub fn usr_addr_bitlen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn usr_dummy_cyclelen(&mut self) -> crate::FieldWriter<'_, USER1_SPEC, 6> {
        <crate::FieldWriter<'_, USER1_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn usr_dbytelen(&mut self) -> crate::FieldWriter<'_, USER1_SPEC, 3> {
        <crate::FieldWriter<'_, USER1_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 26:31"]
    #[inline(always)]
    pub fn usr_addr_bitlen(&mut self) -> crate::FieldWriter<'_, USER1_SPEC, 6> {
        <crate::FieldWriter<'_, USER1_SPEC, 6>>::new(self, 26)
    }
}
#[doc = "`USER1` register"]
pub struct USER1_SPEC;
unsafe impl crate::RegisterSpec for USER1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
