#[doc = "Register `RD_REPEAT_DATA_ERR5` reader"]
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
    #[doc = "Bit 2 - Represents the programming error of EFUSE_DCDC_VSET_EN"]
    #[inline(always)]
    pub fn dcdc_vset_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents the programming error of EFUSE_DIS_WDT"]
    #[inline(always)]
    pub fn dis_wdt_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents the programming error of EFUSE_DIS_SWD"]
    #[inline(always)]
    pub fn dis_swd_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents the programming error of EFUSE_SECURE_BOOT_SHA384_EN"]
    #[inline(always)]
    pub fn secure_boot_sha384_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:15 - Represents the programming error of EFUSE_BOOTLOADER_ANTI_ROLLBACK_SECURE_VERSION"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_secure_version_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16 - Represents the programming error of EFUSE_BOOTLOADER_ANTI_ROLLBACK_EN"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents the programming error of EFUSE_BOOTLOADER_ANTI_ROLLBACK_UPDATE_IN_ROM"]
    #[inline(always)]
    pub fn bootloader_anti_rollback_update_in_rom_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:29 - Represents the programming error of EFUSE_RECOVERY_BOOTLOADER_FLASH_SECTOR"]
    #[inline(always)]
    pub fn recovery_bootloader_flash_sector_err(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x0fff) as u16)
    }
    #[doc = "Bits 30:31 - Represents the programming error of EFUSE_RMA_ENA"]
    #[inline(always)]
    pub fn rma_ena_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR5` register"]
pub struct RD_REPEAT_DATA_ERR5_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR5_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
