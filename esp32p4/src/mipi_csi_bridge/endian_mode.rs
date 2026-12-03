#[doc = "Register `ENDIAN_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENDIAN_MODE` writer"]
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
    #[doc = "Bit 0 - endianness order in bytes. 2'h0 is normal mode and 2'h3 is useful to YUV420(Legacy) when isp is bapassed."]
    #[inline(always)]
    pub fn byte_endian_order(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - N/A"]
    #[inline(always)]
    pub fn bit_endian_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - endianness order in bytes. 2'h0 is normal mode and 2'h3 is useful to YUV420(Legacy) when isp is bapassed."]
    #[inline(always)]
    pub fn byte_endian_order(&mut self) -> crate::BitWriter<'_, ENDIAN_MODE_SPEC> {
        <crate::BitWriter<'_, ENDIAN_MODE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - N/A"]
    #[inline(always)]
    pub fn bit_endian_order(&mut self) -> crate::BitWriter<'_, ENDIAN_MODE_SPEC> {
        <crate::BitWriter<'_, ENDIAN_MODE_SPEC>>::new(self, 1)
    }
}
#[doc = "`ENDIAN_MODE` register"]
pub struct ENDIAN_MODE_SPEC;
unsafe impl crate::RegisterSpec for ENDIAN_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
