#[doc = "Register `ENTRY%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENTRY%s` writer"]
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
    #[doc = "Bits 0:13 - Physical page number"]
    #[inline(always)]
    pub fn paddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bit 14 - Set to mark this entry invalid"]
    #[inline(always)]
    pub fn invalid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Map to flash when set"]
    #[inline(always)]
    pub fn access_flash(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Map to SPIRAM/PSRAM when set"]
    #[inline(always)]
    pub fn access_spiram(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:13 - Physical page number"]
    #[inline(always)]
    pub fn paddr(&mut self) -> crate::FieldWriter<'_, ENTRY_SPEC, 14, u16> {
        <crate::FieldWriter<'_, ENTRY_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bit 14 - Set to mark this entry invalid"]
    #[inline(always)]
    pub fn invalid(&mut self) -> crate::BitWriter<'_, ENTRY_SPEC> {
        <crate::BitWriter<'_, ENTRY_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Map to flash when set"]
    #[inline(always)]
    pub fn access_flash(&mut self) -> crate::BitWriter<'_, ENTRY_SPEC> {
        <crate::BitWriter<'_, ENTRY_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Map to SPIRAM/PSRAM when set"]
    #[inline(always)]
    pub fn access_spiram(&mut self) -> crate::BitWriter<'_, ENTRY_SPEC> {
        <crate::BitWriter<'_, ENTRY_SPEC>>::new(self, 16)
    }
}
#[doc = "`ENTRY%s` register"]
pub struct ENTRY_SPEC;
unsafe impl crate::RegisterSpec for ENTRY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
