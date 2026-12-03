#[doc = "Register `RD_REPEAT_DATA_ERR1` reader"]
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
    #[doc = "Bits 0:3 - Represents the programming error of EFUSE_KM_DISABLE_DEPLOY_MODE"]
    #[inline(always)]
    pub fn km_disable_deploy_mode_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - Represents the programming error of EFUSE_KM_RND_SWITCH_CYCLE"]
    #[inline(always)]
    pub fn km_rnd_switch_cycle_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:9 - Represents the programming error of EFUSE_KM_DEPLOY_ONLY_ONCE"]
    #[inline(always)]
    pub fn km_deploy_only_once_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x0f) as u8)
    }
    #[doc = "Bits 10:13 - Represents the programming error of EFUSE_FORCE_USE_KEY_MANAGER_KEY"]
    #[inline(always)]
    pub fn force_use_key_manager_key_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x0f) as u8)
    }
    #[doc = "Bit 14 - Represents the programming error of EFUSE_FORCE_DISABLE_SW_INIT_KEY"]
    #[inline(always)]
    pub fn force_disable_sw_init_key_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 16:17 - Represents the programming error of EFUSE_WDT_DELAY_SEL"]
    #[inline(always)]
    pub fn wdt_delay_sel_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:20 - Represents the programming error of EFUSE_SPI_BOOT_CRYPT_CNT"]
    #[inline(always)]
    pub fn spi_boot_crypt_cnt_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bit 21 - Represents the programming error of EFUSE_SECURE_BOOT_KEY_REVOKE0"]
    #[inline(always)]
    pub fn secure_boot_key_revoke0_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents the programming error of EFUSE_SECURE_BOOT_KEY_REVOKE1"]
    #[inline(always)]
    pub fn secure_boot_key_revoke1_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Represents the programming error of EFUSE_SECURE_BOOT_KEY_REVOKE2"]
    #[inline(always)]
    pub fn secure_boot_key_revoke2_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:27 - Represents the programming error of EFUSE_KEY_PURPOSE_0"]
    #[inline(always)]
    pub fn key_purpose_0_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Represents the programming error of EFUSE_KEY_PURPOSE_1"]
    #[inline(always)]
    pub fn key_purpose_1_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR1` register"]
pub struct RD_REPEAT_DATA_ERR1_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
