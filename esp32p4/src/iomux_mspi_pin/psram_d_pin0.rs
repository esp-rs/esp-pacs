#[doc = "Register `PSRAM_D_PIN0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PSRAM_D_PIN0` writer"]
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
    #[doc = "Bits 0:3 - psram d dli"]
    #[inline(always)]
    pub fn dli(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - psram d dlc"]
    #[inline(always)]
    pub fn dlc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - psram d sl"]
    #[inline(always)]
    pub fn hys(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - psram d wpu"]
    #[inline(always)]
    pub fn wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - psram d wpd"]
    #[inline(always)]
    pub fn wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:14 - psram d drv"]
    #[inline(always)]
    pub fn drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - psram d hold"]
    #[inline(always)]
    pub fn hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - psram d dli"]
    #[inline(always)]
    pub fn dli(&mut self) -> crate::FieldWriter<'_, PSRAM_D_PIN0_SPEC, 4> {
        <crate::FieldWriter<'_, PSRAM_D_PIN0_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - psram d dlc"]
    #[inline(always)]
    pub fn dlc(&mut self) -> crate::FieldWriter<'_, PSRAM_D_PIN0_SPEC, 4> {
        <crate::FieldWriter<'_, PSRAM_D_PIN0_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8 - psram d sl"]
    #[inline(always)]
    pub fn hys(&mut self) -> crate::BitWriter<'_, PSRAM_D_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_D_PIN0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn ie(&mut self) -> crate::BitWriter<'_, PSRAM_D_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_D_PIN0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - psram d wpu"]
    #[inline(always)]
    pub fn wpu(&mut self) -> crate::BitWriter<'_, PSRAM_D_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_D_PIN0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - psram d wpd"]
    #[inline(always)]
    pub fn wpd(&mut self) -> crate::BitWriter<'_, PSRAM_D_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_D_PIN0_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:14 - psram d drv"]
    #[inline(always)]
    pub fn drv(&mut self) -> crate::FieldWriter<'_, PSRAM_D_PIN0_SPEC, 3> {
        <crate::FieldWriter<'_, PSRAM_D_PIN0_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 15 - psram d hold"]
    #[inline(always)]
    pub fn hold(&mut self) -> crate::BitWriter<'_, PSRAM_D_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_D_PIN0_SPEC>>::new(self, 15)
    }
}
#[doc = "`PSRAM_D_PIN0` register"]
pub struct PSRAM_D_PIN0_SPEC;
unsafe impl crate::RegisterSpec for PSRAM_D_PIN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000;
}
