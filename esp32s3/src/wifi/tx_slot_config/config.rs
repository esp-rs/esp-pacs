#[doc = "Register `CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG` writer"]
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
    #[doc = "Bits 0:11 - ACK/CTS timeout"]
    #[inline(always)]
    pub fn timeout(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:21 - Backoff slots"]
    #[inline(always)]
    pub fn backoff_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 24:27 - Arbitration interframe space number"]
    #[inline(always)]
    pub fn aifsn(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - ACK/CTS timeout"]
    #[inline(always)]
    pub fn timeout(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:21 - Backoff slots"]
    #[inline(always)]
    pub fn backoff_time(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 10, u16>>::new(self, 12)
    }
    #[doc = "Bits 24:27 - Arbitration interframe space number"]
    #[inline(always)]
    pub fn aifsn(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 4> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 4>>::new(self, 24)
    }
}
#[doc = "`CONFIG` register"]
pub struct CONFIG_SPEC;
unsafe impl crate::RegisterSpec for CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
