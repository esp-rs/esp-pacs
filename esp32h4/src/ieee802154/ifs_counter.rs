#[doc = "Register `IFS_COUNTER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IFS_COUNTER` writer"]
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
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn ifs_counter(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ifs_counter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn ifs_counter(&mut self) -> crate::FieldWriter<'_, IFS_COUNTER_SPEC, 10, u16> {
        <crate::FieldWriter<'_, IFS_COUNTER_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ifs_counter_en(&mut self) -> crate::BitWriter<'_, IFS_COUNTER_SPEC> {
        <crate::BitWriter<'_, IFS_COUNTER_SPEC>>::new(self, 16)
    }
}
#[doc = "`IFS_COUNTER` register"]
pub struct IFS_COUNTER_SPEC;
unsafe impl crate::RegisterSpec for IFS_COUNTER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
