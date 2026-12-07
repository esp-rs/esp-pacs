#[doc = "Register `RD_REPEAT_ERR2` reader"]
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
    #[doc = "Bits 0:3 - Any bit equal to 1 denotes a programming error in EFUSE_KEY_PURPOSE_2."]
    #[inline(always)]
    pub fn key_purpose_2_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Any bit equal to 1 denotes a programming error in EFUSE_KEY_PURPOSE_3."]
    #[inline(always)]
    pub fn key_purpose_3_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Any bit equal to 1 denotes a programming error in EFUSE_KEY_PURPOSE_4."]
    #[inline(always)]
    pub fn key_purpose_4_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Any bit equal to 1 denotes a programming error in EFUSE_KEY_PURPOSE_5."]
    #[inline(always)]
    pub fn key_purpose_5_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Any bit equal to 1 denotes a programming error in EFUSE_KEY_PURPOSE_6."]
    #[inline(always)]
    pub fn key_purpose_6_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20 - Any bit equal to 1 denotes a programming error in EFUSE_SECURE_BOOT_EN."]
    #[inline(always)]
    pub fn secure_boot_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Any bit equal to 1 denotes a programming error in EFUSE_SECURE_BOOT_AGGRESSIVE_REVOKE."]
    #[inline(always)]
    pub fn secure_boot_aggressive_revoke_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:27 - Any bit equal to 1 denotes a programming error in EFUSE_RPT4_RESERVED1."]
    #[inline(always)]
    pub fn rpt4_reserved1_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x3f) as u8)
    }
    #[doc = "Bits 28:31 - Any bit equal to 1 denotes a programming error in EFUSE_FLASH_TPUW."]
    #[inline(always)]
    pub fn flash_tpuw_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`RD_REPEAT_ERR2` register"]
pub struct RD_REPEAT_ERR2_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_ERR2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
