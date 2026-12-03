#[doc = "Register `CMD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CMD` writer"]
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
    #[doc = "Bits 0:13 - Command content"]
    #[inline(always)]
    pub fn val(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bit 31 - Bit is set by HW when command is done"]
    #[inline(always)]
    pub fn done(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:13 - Command content"]
    #[inline(always)]
    pub fn val(&mut self) -> crate::FieldWriter<'_, CMD_SPEC, 14, u16> {
        <crate::FieldWriter<'_, CMD_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bit 31 - Bit is set by HW when command is done"]
    #[inline(always)]
    pub fn done(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 31)
    }
}
#[doc = "`CMD` register"]
pub struct CMD_SPEC;
unsafe impl crate::RegisterSpec for CMD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
