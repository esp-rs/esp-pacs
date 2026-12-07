#[doc = "Register `LACTCONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LACTCONFIG` writer"]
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
    #[doc = "Bit 6 - Reserved."]
    #[inline(always)]
    pub fn use_reftick(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved."]
    #[inline(always)]
    pub fn rtc_only(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved."]
    #[inline(always)]
    pub fn cpst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved."]
    #[inline(always)]
    pub fn lac_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved."]
    #[inline(always)]
    pub fn alarm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved."]
    #[inline(always)]
    pub fn level_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved."]
    #[inline(always)]
    pub fn edge_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:28 - Reserved."]
    #[inline(always)]
    pub fn divider(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 13) & 0xffff) as u16)
    }
    #[doc = "Bit 29 - Reserved."]
    #[inline(always)]
    pub fn autoreload(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Reserved."]
    #[inline(always)]
    pub fn increase(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reserved."]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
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
    #[doc = "Bit 6 - Reserved."]
    #[inline(always)]
    pub fn use_reftick(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved."]
    #[inline(always)]
    pub fn rtc_only(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved."]
    #[inline(always)]
    pub fn cpst_en(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved."]
    #[inline(always)]
    pub fn lac_en(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved."]
    #[inline(always)]
    pub fn alarm_en(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved."]
    #[inline(always)]
    pub fn level_int_en(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Reserved."]
    #[inline(always)]
    pub fn edge_int_en(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:28 - Reserved."]
    #[inline(always)]
    pub fn divider(&mut self) -> crate::FieldWriter<'_, LACTCONFIG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, LACTCONFIG_SPEC, 16, u16>>::new(self, 13)
    }
    #[doc = "Bit 29 - Reserved."]
    #[inline(always)]
    pub fn autoreload(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Reserved."]
    #[inline(always)]
    pub fn increase(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Reserved."]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, LACTCONFIG_SPEC> {
        <crate::BitWriter<'_, LACTCONFIG_SPEC>>::new(self, 31)
    }
}
#[doc = "`LACTCONFIG` register"]
pub struct LACTCONFIG_SPEC;
unsafe impl crate::RegisterSpec for LACTCONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6000_2300;
}
