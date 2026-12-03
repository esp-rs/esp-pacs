#[doc = "Register `RD_REPEAT_DATA2` reader"]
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
    #[doc = "Bits 0:3 - Represents the purpose of Key2. See Table tab:efuse-key-purpose.\\\\"]
    #[inline(always)]
    pub fn key_purpose_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Represents the purpose of Key3. See Table tab:efuse-key-purpose.\\\\"]
    #[inline(always)]
    pub fn key_purpose_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Represents the purpose of Key4. See Table tab:efuse-key-purpose.\\\\"]
    #[inline(always)]
    pub fn key_purpose_4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Represents the purpose of Key5. See Table tab:efuse-key-purpose.\\\\"]
    #[inline(always)]
    pub fn key_purpose_5(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:17 - Represents the security level of anti-DPA attack. The level is adjusted by configuring the clock random frequency division mode.\\\\ 0: Security level is SEC_DPA_OFF\\\\ 1: Security level is SEC_DPA_LOW\\\\ 2: Security level is SEC_DPA_MIDDLE\\\\ 3: Security level is SEC_DPA_HIGH\\\\ For more information, please refer to Chapter mod:sysreg > Section sec:sysreg-anti-dpa-attack-security-control.\\\\"]
    #[inline(always)]
    pub fn sec_dpa_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - Represents select IO LDO voltage to 1.8V or 3.3V.\\\\ 1: 1.8V\\\\ 0: 3.3V\\\\"]
    #[inline(always)]
    pub fn io_ldo_1p8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Represents whether defense against DPA attack is enabled.\\\\ 1: Enabled\\\\ 0: Disabled\\\\"]
    #[inline(always)]
    pub fn crypt_dpa_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents whether Secure Boot is enabled.\\\\ 1: Enabled\\\\ 0: Disabled\\\\"]
    #[inline(always)]
    pub fn secure_boot_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents whether aggressive revocation of Secure Boot is enabled.\\\\ 1: Enabled\\\\ 0: Disabled\\\\"]
    #[inline(always)]
    pub fn secure_boot_aggressive_revoke(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:26 - Represents whether to enable power glitch function when chip power on.\\\\"]
    #[inline(always)]
    pub fn powerglitch_en1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x1f) as u8)
    }
    #[doc = "Bit 27 - Represents whether change DCDC to CCM mode."]
    #[inline(always)]
    pub fn dcdc_ccm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:31 - Represents the flash waiting time after power-up. Measurement unit: ms.\\\\ When the value is less than 15, the waiting time is the programmed value. Otherwise, the waiting time is a fixed value, i.e. 30 ms.\\\\"]
    #[inline(always)]
    pub fn flash_tpuw(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`RD_REPEAT_DATA2` register"]
pub struct RD_REPEAT_DATA2_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
