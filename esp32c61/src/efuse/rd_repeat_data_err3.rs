#[doc = "Register `RD_REPEAT_DATA_ERR3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Represents the programming error of EFUSE_BOOTLOADER_ANTI_ROLLBACK_SECURE_VERSION"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_secure_version_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4 - Represents the programming error of EFUSE_BOOTLOADER_ANTI_ROLLBACK_EN"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents the programming error of EFUSE_BOOTLOADER_ANTI_ROLLBACK_UPDATE_IN_ROM"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_update_in_rom_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:17 - Represents the programming error of EFUSE_RECOVERY_BOOTLOADER_FLASH_SECTOR"]
    #[inline(always)]
    pub fn recovery_bootloader_flash_sector_err(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 6) & 0x0fff) as u16)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR3` register"]
pub struct RD_REPEAT_DATA_ERR3_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
