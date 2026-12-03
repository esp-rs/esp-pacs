#[doc = "Register `RD_MAC_SYS3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_MAC_SYS3` writer"]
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
    #[doc = "Bits 0:17 - Reserved."]
    #[inline(always)]
    pub fn mac_reserved_2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:21 - Represents the first 14-bit of zeroth part of system data."]
    #[inline(always)]
    pub fn wafer_version_minor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn wafer_version_major(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn disable_wafer_version_major(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn disable_blk_version_major(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:28"]
    #[inline(always)]
    pub fn blk_version_minor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bits 29:30"]
    #[inline(always)]
    pub fn blk_version_major(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn psram_cap(&self) -> crate::BitReader {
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
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn wafer_version_major(&mut self) -> crate::FieldWriter<'_, RD_MAC_SYS3_SPEC, 2> {
        <crate::FieldWriter<'_, RD_MAC_SYS3_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn disable_wafer_version_major(&mut self) -> crate::BitWriter<'_, RD_MAC_SYS3_SPEC> {
        <crate::BitWriter<'_, RD_MAC_SYS3_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn disable_blk_version_major(&mut self) -> crate::BitWriter<'_, RD_MAC_SYS3_SPEC> {
        <crate::BitWriter<'_, RD_MAC_SYS3_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:28"]
    #[inline(always)]
    pub fn blk_version_minor(&mut self) -> crate::FieldWriter<'_, RD_MAC_SYS3_SPEC, 3> {
        <crate::FieldWriter<'_, RD_MAC_SYS3_SPEC, 3>>::new(self, 26)
    }
    #[doc = "Bits 29:30"]
    #[inline(always)]
    pub fn blk_version_major(&mut self) -> crate::FieldWriter<'_, RD_MAC_SYS3_SPEC, 2> {
        <crate::FieldWriter<'_, RD_MAC_SYS3_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn psram_cap(&mut self) -> crate::BitWriter<'_, RD_MAC_SYS3_SPEC> {
        <crate::BitWriter<'_, RD_MAC_SYS3_SPEC>>::new(self, 31)
    }
}
#[doc = "`RD_MAC_SYS3` register"]
pub struct RD_MAC_SYS3_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
