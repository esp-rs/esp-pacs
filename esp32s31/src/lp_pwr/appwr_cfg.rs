#[doc = "Register `APPWR_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APPWR_CFG` writer"]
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
    #[doc = "Bits 0:7 - the wait timer config for ap sys"]
    #[inline(always)]
    pub fn stall_wait_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - the backup enable config register for ap sys"]
    #[inline(always)]
    pub fn backup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:13 - restore mode config register for apsys"]
    #[inline(always)]
    pub fn restore_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x1f) as u8)
    }
    #[doc = "Bits 14:18 - backup mode config register for apsys"]
    #[inline(always)]
    pub fn backup_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x1f) as u8)
    }
    #[doc = "Bit 19 - 1: enable hpcpu stall 0: disable hpcpu stall"]
    #[inline(always)]
    pub fn hpcpu_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - the wait timer config for ap sys"]
    #[inline(always)]
    pub fn stall_wait_timer(&mut self) -> crate::FieldWriter<'_, APPWR_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, APPWR_CFG_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - the backup enable config register for ap sys"]
    #[inline(always)]
    pub fn backup_en(&mut self) -> crate::BitWriter<'_, APPWR_CFG_SPEC> {
        <crate::BitWriter<'_, APPWR_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:13 - restore mode config register for apsys"]
    #[inline(always)]
    pub fn restore_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CFG_SPEC, 5> {
        <crate::FieldWriter<'_, APPWR_CFG_SPEC, 5>>::new(self, 9)
    }
    #[doc = "Bits 14:18 - backup mode config register for apsys"]
    #[inline(always)]
    pub fn backup_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CFG_SPEC, 5> {
        <crate::FieldWriter<'_, APPWR_CFG_SPEC, 5>>::new(self, 14)
    }
    #[doc = "Bit 19 - 1: enable hpcpu stall 0: disable hpcpu stall"]
    #[inline(always)]
    pub fn hpcpu_stall_en(&mut self) -> crate::BitWriter<'_, APPWR_CFG_SPEC> {
        <crate::BitWriter<'_, APPWR_CFG_SPEC>>::new(self, 19)
    }
}
#[doc = "`APPWR_CFG` register"]
pub struct APPWR_CFG_SPEC;
unsafe impl crate::RegisterSpec for APPWR_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0008_0000;
}
