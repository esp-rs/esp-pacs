#[doc = "Register `LOCK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOCK` writer"]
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
    #[doc = "Bits 0:4 - Write 1 to lock reg_use_efuse_key. Each bit locks the corresponding bit of reg_use_efuse_key."]
    #[inline(always)]
    pub fn use_efuse_key_lock(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - Write 1 to lock reg_rnd_switch_cycle."]
    #[inline(always)]
    pub fn rnd_switch_cycle_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Write 1 to lock reg_use_sw_init_key."]
    #[inline(always)]
    pub fn use_sw_init_key_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Write 1 to lock reg_flash_key_len."]
    #[inline(always)]
    pub fn flash_key_len_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Write 1 to lock reg_psram_key_len."]
    #[inline(always)]
    pub fn psram_key_len_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Write 1 to lock reg_use_efuse_key. Each bit locks the corresponding bit of reg_use_efuse_key."]
    #[inline(always)]
    pub fn use_efuse_key_lock(&mut self) -> crate::FieldWriter<'_, LOCK_SPEC, 5> {
        <crate::FieldWriter<'_, LOCK_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bit 5 - Write 1 to lock reg_rnd_switch_cycle."]
    #[inline(always)]
    pub fn rnd_switch_cycle_lock(&mut self) -> crate::BitWriter<'_, LOCK_SPEC> {
        <crate::BitWriter<'_, LOCK_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to lock reg_use_sw_init_key."]
    #[inline(always)]
    pub fn use_sw_init_key_lock(&mut self) -> crate::BitWriter<'_, LOCK_SPEC> {
        <crate::BitWriter<'_, LOCK_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Write 1 to lock reg_flash_key_len."]
    #[inline(always)]
    pub fn flash_key_len_lock(&mut self) -> crate::BitWriter<'_, LOCK_SPEC> {
        <crate::BitWriter<'_, LOCK_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Write 1 to lock reg_psram_key_len."]
    #[inline(always)]
    pub fn psram_key_len_lock(&mut self) -> crate::BitWriter<'_, LOCK_SPEC> {
        <crate::BitWriter<'_, LOCK_SPEC>>::new(self, 8)
    }
}
#[doc = "`LOCK` register"]
pub struct LOCK_SPEC;
unsafe impl crate::RegisterSpec for LOCK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
