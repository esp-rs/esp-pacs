#[doc = "Register `CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL2` writer"]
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
    #[doc = "Bits 0:12"]
    #[inline(always)]
    pub fn cs_setup_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 13:25"]
    #[inline(always)]
    pub fn cs_hold_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 13) & 0x1fff) as u16)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sync_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:12"]
    #[inline(always)]
    pub fn cs_setup_time(&mut self) -> crate::FieldWriter<'_, CTRL2_SPEC, 13, u16> {
        <crate::FieldWriter<'_, CTRL2_SPEC, 13, u16>>::new(self, 0)
    }
    #[doc = "Bits 13:25"]
    #[inline(always)]
    pub fn cs_hold_time(&mut self) -> crate::FieldWriter<'_, CTRL2_SPEC, 13, u16> {
        <crate::FieldWriter<'_, CTRL2_SPEC, 13, u16>>::new(self, 13)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sync_reset(&mut self) -> crate::BitWriter<'_, CTRL2_SPEC> {
        <crate::BitWriter<'_, CTRL2_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL2` register"]
pub struct CTRL2_SPEC;
unsafe impl crate::RegisterSpec for CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
