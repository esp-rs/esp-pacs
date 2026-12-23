#[doc = "Register `RD_REPEAT_DATA1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Selects RTC watchdog timeout threshold, in unit of slow clock cycle. 0: 40000. 1: 80000. 2: 160000. 3:320000.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WDT_DELAY_SEL {
    #[doc = "0: 40000 slow clock cycles."]
    Cycles40000  = 0,
    #[doc = "1: 80000 slow clock cycles."]
    Cycles80000  = 1,
    #[doc = "2: 160000 slow clock cycles."]
    Cycles160000 = 2,
    #[doc = "3: 320000 slow clock cycles."]
    Cycles320000 = 3,
}
impl From<WDT_DELAY_SEL> for u8 {
    #[inline(always)]
    fn from(variant: WDT_DELAY_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WDT_DELAY_SEL {
    type Ux = u8;
}
impl crate::IsEnum for WDT_DELAY_SEL {}
impl crate::FieldReader<WDT_DELAY_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WDT_DELAY_SEL {
        match self.bits {
            0 => WDT_DELAY_SEL::Cycles40000,
            1 => WDT_DELAY_SEL::Cycles80000,
            2 => WDT_DELAY_SEL::Cycles160000,
            3 => WDT_DELAY_SEL::Cycles320000,
            _ => unreachable!(),
        }
    }
    #[doc = "40000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles40000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles40000
    }
    #[doc = "80000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles80000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles80000
    }
    #[doc = "160000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles160000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles160000
    }
    #[doc = "320000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles320000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles320000
    }
}
#[doc = "Purpose of Key0.\n\nValue on reset: 0"]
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
    #[doc = "Bits 0:15 - Reserved (used for four backups method)."]
    #[inline(always)]
    pub fn rpt4_reserved2(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17 - Selects RTC watchdog timeout threshold, in unit of slow clock cycle. 0: 40000. 1: 80000. 2: 160000. 3:320000."]
    #[inline(always)]
    pub fn wdt_delay_sel(&self) -> crate::FieldReader<WDT_DELAY_SEL> {
        <crate::FieldReader<WDT_DELAY_SEL>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:20 - Set this bit to enable SPI boot encrypt/decrypt. Odd number of 1: enable. even number of 1: disable."]
    #[inline(always)]
    pub fn spi_boot_crypt_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bit 21 - Set this bit to enable revoking first secure boot key."]
    #[inline(always)]
    pub fn secure_boot_key_revoke0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Set this bit to enable revoking second secure boot key."]
    #[inline(always)]
    pub fn secure_boot_key_revoke1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set this bit to enable revoking third secure boot key."]
    #[inline(always)]
    pub fn secure_boot_key_revoke2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:27 - Purpose of Key0."]
    #[inline(always)]
    pub fn key_purpose_0(&self) -> crate::FieldReader<KEY_PURPOSE> {
        <crate::FieldReader<KEY_PURPOSE>>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Purpose of Key1."]
    #[inline(always)]
    pub fn key_purpose_1(&self) -> crate::FieldReader<KEY_PURPOSE> {
        <crate::FieldReader<KEY_PURPOSE>>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`RD_REPEAT_DATA1` register"]
pub struct RD_REPEAT_DATA1_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
