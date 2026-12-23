#[doc = "Register `RD_REPEAT_DATA2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Purpose of Key2.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum KEY_PURPOSE {
    #[doc = "0: User purposes."]
    User                     = 0,
    #[doc = "4: XTS_AES_128_KEY (flash encryption)."]
    XtsAes128key             = 4,
    #[doc = "5: HMAC_DOWN_ALL (JTAG re-enable and Digital Signature)."]
    HmacDownAll              = 5,
    #[doc = "6: HMAC_DOWN_JTAG (JTAG re-enable)."]
    HmacDownJtag             = 6,
    #[doc = "7: HMAC_DOWN_DIGITAL_SIGNATURE (Digital Signature key derivation)."]
    HmacDownDigitalSignature = 7,
    #[doc = "8: HMAC_UP (user HMAC calculation)."]
    HmacUp                   = 8,
    #[doc = "9: SECURE_BOOT_DIGEST0 (Secure Boot V2 public key digest 0)."]
    SecureBootDigest0        = 9,
    #[doc = "10: SECURE_BOOT_DIGEST1 (Secure Boot V2 public key digest 1)."]
    SecureBootDigest1        = 10,
    #[doc = "11: SECURE_BOOT_DIGEST2 (Secure Boot V2 public key digest 2)."]
    SecureBootDigest2        = 11,
}
impl From<KEY_PURPOSE> for u8 {
    #[inline(always)]
    fn from(variant: KEY_PURPOSE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for KEY_PURPOSE {
    type Ux = u8;
}
impl crate::IsEnum for KEY_PURPOSE {}
impl crate::FieldReader<KEY_PURPOSE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<KEY_PURPOSE> {
        match self.bits {
            0 => Some(KEY_PURPOSE::User),
            4 => Some(KEY_PURPOSE::XtsAes128key),
            5 => Some(KEY_PURPOSE::HmacDownAll),
            6 => Some(KEY_PURPOSE::HmacDownJtag),
            7 => Some(KEY_PURPOSE::HmacDownDigitalSignature),
            8 => Some(KEY_PURPOSE::HmacUp),
            9 => Some(KEY_PURPOSE::SecureBootDigest0),
            10 => Some(KEY_PURPOSE::SecureBootDigest1),
            11 => Some(KEY_PURPOSE::SecureBootDigest2),
            _ => None,
        }
    }
    #[doc = "User purposes."]
    #[inline(always)]
    pub fn is_user(&self) -> bool {
        *self == KEY_PURPOSE::User
    }
    #[doc = "XTS_AES_128_KEY (flash encryption)."]
    #[inline(always)]
    pub fn is_xts_aes128key(&self) -> bool {
        *self == KEY_PURPOSE::XtsAes128key
    }
    #[doc = "HMAC_DOWN_ALL (JTAG re-enable and Digital Signature)."]
    #[inline(always)]
    pub fn is_hmac_down_all(&self) -> bool {
        *self == KEY_PURPOSE::HmacDownAll
    }
    #[doc = "HMAC_DOWN_JTAG (JTAG re-enable)."]
    #[inline(always)]
    pub fn is_hmac_down_jtag(&self) -> bool {
        *self == KEY_PURPOSE::HmacDownJtag
    }
    #[doc = "HMAC_DOWN_DIGITAL_SIGNATURE (Digital Signature key derivation)."]
    #[inline(always)]
    pub fn is_hmac_down_digital_signature(&self) -> bool {
        *self == KEY_PURPOSE::HmacDownDigitalSignature
    }
    #[doc = "HMAC_UP (user HMAC calculation)."]
    #[inline(always)]
    pub fn is_hmac_up(&self) -> bool {
        *self == KEY_PURPOSE::HmacUp
    }
    #[doc = "SECURE_BOOT_DIGEST0 (Secure Boot V2 public key digest 0)."]
    #[inline(always)]
    pub fn is_secure_boot_digest0(&self) -> bool {
        *self == KEY_PURPOSE::SecureBootDigest0
    }
    #[doc = "SECURE_BOOT_DIGEST1 (Secure Boot V2 public key digest 1)."]
    #[inline(always)]
    pub fn is_secure_boot_digest1(&self) -> bool {
        *self == KEY_PURPOSE::SecureBootDigest1
    }
    #[doc = "SECURE_BOOT_DIGEST2 (Secure Boot V2 public key digest 2)."]
    #[inline(always)]
    pub fn is_secure_boot_digest2(&self) -> bool {
        *self == KEY_PURPOSE::SecureBootDigest2
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Purpose of Key2."]
    #[inline(always)]
    pub fn key_purpose_2(&self) -> crate::FieldReader<KEY_PURPOSE> {
        <crate::FieldReader<KEY_PURPOSE>>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Purpose of Key3."]
    #[inline(always)]
    pub fn key_purpose_3(&self) -> crate::FieldReader<KEY_PURPOSE> {
        <crate::FieldReader<KEY_PURPOSE>>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Purpose of Key4."]
    #[inline(always)]
    pub fn key_purpose_4(&self) -> crate::FieldReader<KEY_PURPOSE> {
        <crate::FieldReader<KEY_PURPOSE>>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Purpose of Key5."]
    #[inline(always)]
    pub fn key_purpose_5(&self) -> crate::FieldReader<KEY_PURPOSE> {
        <crate::FieldReader<KEY_PURPOSE>>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Reserved (used for four backups method)."]
    #[inline(always)]
    pub fn rpt4_reserved3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20 - Set this bit to enable secure boot."]
    #[inline(always)]
    pub fn secure_boot_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to enable revoking aggressive secure boot."]
    #[inline(always)]
    pub fn secure_boot_aggressive_revoke(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:27 - Reserved (used for four backups method)."]
    #[inline(always)]
    pub fn rpt4_reserved0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x3f) as u8)
    }
    #[doc = "Bits 28:31 - Configures flash waiting time after power-up, in unit of ms. If the value is less than 15, the waiting time is the configurable value; Otherwise, the waiting time is twice the configurable value."]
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
