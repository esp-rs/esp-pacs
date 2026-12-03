#[doc = "Register `ANA_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_CONF0` writer"]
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
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn ana_conf0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn ana_status0(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn ana_conf0(&mut self) -> crate::FieldWriter<'_, ANA_CONF0_SPEC, 24, u32> {
        <crate::FieldWriter<'_, ANA_CONF0_SPEC, 24, u32>>::new(self, 0)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn ana_status0(&mut self) -> crate::FieldWriter<'_, ANA_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, ANA_CONF0_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`ANA_CONF0` register"]
pub struct ANA_CONF0_SPEC;
unsafe impl crate::RegisterSpec for ANA_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xe408;
}
