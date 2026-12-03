#[doc = "Register `RD_REPEAT_DATA5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_REPEAT_DATA5` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn rd_reserve_0_192(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Select dcdc vset use efuse_dcdc_vset."]
    #[inline(always)]
    pub fn dcdc_vset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to disable watch dog."]
    #[inline(always)]
    pub fn dis_wdt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to disable super-watchdog."]
    #[inline(always)]
    pub fn dis_swd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:10"]
    #[inline(always)]
    pub fn rd_reserve_0_197(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x3f) as u8)
    }
    #[doc = "Bit 11 - Represents whether secure boot using SHA-384 is enabled. 0: Disable 1: Enable"]
    #[inline(always)]
    pub fn secure_boot_sha384_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:15 - Represents the anti-rollback secure version of the 2nd stage bootloader used by the ROM bootloader."]
    #[inline(always)]
    pub fn bootloader_anti_rollback_secure_version(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16 - Represents whether the ani-rollback check for the 2nd stage bootloader is enabled.\\\\1: Enabled\\\\0: Disabled\\\\"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents whether the ani-rollback SECURE_VERSION will be updated from the ROM bootloader.\\\\1: Enable\\\\0: Disable\\\\"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_update_in_rom(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:29 - Represents the starting flash sector (flash sector size is 0x1000) of the recovery bootloader used by the ROM bootloader If the primary bootloader fails. 0 and 0xFFF - this feature is disabled."]
    #[inline(always)]
    pub fn recovery_bootloader_flash_sector(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x0fff) as u16)
    }
    #[doc = "Bits 30:31 - Represents whether rma function is supported in download mode.\\\\ 2'b01/2'b10: enabled\\\\2'b00/2'b11: disabled\\\\"]
    #[inline(always)]
    pub fn rma_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn rd_reserve_0_192(&mut self) -> crate::FieldWriter<'_, RD_REPEAT_DATA5_SPEC, 2> {
        <crate::FieldWriter<'_, RD_REPEAT_DATA5_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 5:10"]
    #[inline(always)]
    pub fn rd_reserve_0_197(&mut self) -> crate::FieldWriter<'_, RD_REPEAT_DATA5_SPEC, 6> {
        <crate::FieldWriter<'_, RD_REPEAT_DATA5_SPEC, 6>>::new(self, 5)
    }
}
#[doc = "`RD_REPEAT_DATA5` register"]
pub struct RD_REPEAT_DATA5_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
