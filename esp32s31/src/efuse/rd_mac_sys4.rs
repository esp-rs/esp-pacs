#[doc = "Register `RD_MAC_SYS4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_MAC_SYS4` writer"]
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
    #[doc = "Bits 0:1 - Represents the second 32-bit of zeroth part of system data."]
    #[inline(always)]
    pub fn psram_cap_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn temp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn psram_vendor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn pkg_version(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:31"]
    #[inline(always)]
    pub fn reserved_1_136(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn temp(&mut self) -> crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 2> {
        <crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn psram_vendor(&mut self) -> crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 2> {
        <crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn pkg_version(&mut self) -> crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 2> {
        <crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:31"]
    #[inline(always)]
    pub fn reserved_1_136(&mut self) -> crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 24, u32> {
        <crate::FieldWriter<'_, RD_MAC_SYS4_SPEC, 24, u32>>::new(self, 8)
    }
}
#[doc = "`RD_MAC_SYS4` register"]
pub struct RD_MAC_SYS4_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
