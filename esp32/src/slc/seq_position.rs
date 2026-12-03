#[doc = "Register `SEQ_POSITION` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEQ_POSITION` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn slc0_seq_position(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn slc1_seq_position(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn slc0_seq_position(&mut self) -> crate::FieldWriter<'_, SEQ_POSITION_SPEC, 8> {
        <crate::FieldWriter<'_, SEQ_POSITION_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn slc1_seq_position(&mut self) -> crate::FieldWriter<'_, SEQ_POSITION_SPEC, 8> {
        <crate::FieldWriter<'_, SEQ_POSITION_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`SEQ_POSITION` register"]
pub struct SEQ_POSITION_SPEC;
unsafe impl crate::RegisterSpec for SEQ_POSITION_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0509;
}
