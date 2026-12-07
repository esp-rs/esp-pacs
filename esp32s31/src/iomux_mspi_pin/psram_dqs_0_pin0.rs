#[doc = "Register `PSRAM_DQS_0_PIN0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PSRAM_DQS_0_PIN0` writer"]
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
    #[doc = "Bit 0 - psram xpd dqs0"]
    #[inline(always)]
    pub fn xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - psram dqs0 phase"]
    #[inline(always)]
    pub fn phase(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:6 - psram dqs0 dli"]
    #[inline(always)]
    pub fn dli(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:10 - psram dqs0 delay 90"]
    #[inline(always)]
    pub fn delay_90(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x0f) as u8)
    }
    #[doc = "Bit 11 - psram dqs0 sl"]
    #[inline(always)]
    pub fn hys(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - psram dqs0 wpu"]
    #[inline(always)]
    pub fn wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - psram dqs0 wpd"]
    #[inline(always)]
    pub fn wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:17 - psram dqs0 drv"]
    #[inline(always)]
    pub fn drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:21 - psram dqs0 delay 270"]
    #[inline(always)]
    pub fn delay_270(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bit 22 - psram dqs hold"]
    #[inline(always)]
    pub fn hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - psram xpd dqs0"]
    #[inline(always)]
    pub fn xpd(&mut self) -> crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - psram dqs0 phase"]
    #[inline(always)]
    pub fn phase(&mut self) -> crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 2> {
        <crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 2>>::new(self, 1)
    }
    #[doc = "Bits 3:6 - psram dqs0 dli"]
    #[inline(always)]
    pub fn dli(&mut self) -> crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 4> {
        <crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 4>>::new(self, 3)
    }
    #[doc = "Bits 7:10 - psram dqs0 delay 90"]
    #[inline(always)]
    pub fn delay_90(&mut self) -> crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 4> {
        <crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 4>>::new(self, 7)
    }
    #[doc = "Bit 11 - psram dqs0 sl"]
    #[inline(always)]
    pub fn hys(&mut self) -> crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn ie(&mut self) -> crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - psram dqs0 wpu"]
    #[inline(always)]
    pub fn wpu(&mut self) -> crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - psram dqs0 wpd"]
    #[inline(always)]
    pub fn wpd(&mut self) -> crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:17 - psram dqs0 drv"]
    #[inline(always)]
    pub fn drv(&mut self) -> crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 3> {
        <crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 3>>::new(self, 15)
    }
    #[doc = "Bits 18:21 - psram dqs0 delay 270"]
    #[inline(always)]
    pub fn delay_270(&mut self) -> crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 4> {
        <crate::FieldWriter<'_, PSRAM_DQS_0_PIN0_SPEC, 4>>::new(self, 18)
    }
    #[doc = "Bit 22 - psram dqs hold"]
    #[inline(always)]
    pub fn hold(&mut self) -> crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC> {
        <crate::BitWriter<'_, PSRAM_DQS_0_PIN0_SPEC>>::new(self, 22)
    }
}
#[doc = "`PSRAM_DQS_0_PIN0` register"]
pub struct PSRAM_DQS_0_PIN0_SPEC;
unsafe impl crate::RegisterSpec for PSRAM_DQS_0_PIN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0002_0000;
}
