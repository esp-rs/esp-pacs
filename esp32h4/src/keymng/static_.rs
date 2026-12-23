#[doc = "Register `STATIC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `STATIC` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this bit to choose flash crypt using xts-aes-256 or xts-aes-128. 1: use xts-aes-256. 0: use xts-aes-128.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XTS_AES_KEY_LEN {
    #[doc = "0: AES-128 (256-bit XTS key)."]
    Aes128 = 0,
    #[doc = "1: AES-256 (512-bit XTS key)."]
    Aes256 = 1,
}
impl From<XTS_AES_KEY_LEN> for bool {
    #[inline(always)]
    fn from(variant: XTS_AES_KEY_LEN) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<XTS_AES_KEY_LEN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> XTS_AES_KEY_LEN {
        match self.bits {
            false => XTS_AES_KEY_LEN::Aes128,
            true => XTS_AES_KEY_LEN::Aes256,
        }
    }
    #[doc = "AES-128 (256-bit XTS key)."]
    #[inline(always)]
    pub fn is_aes128(&self) -> bool {
        *self == XTS_AES_KEY_LEN::Aes128
    }
    #[doc = "AES-256 (512-bit XTS key)."]
    #[inline(always)]
    pub fn is_aes256(&self) -> bool {
        *self == XTS_AES_KEY_LEN::Aes256
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, XTS_AES_KEY_LEN>
where
    REG: crate::RegisterSpec,
{
    #[doc = "AES-128 (256-bit XTS key)."]
    #[inline(always)]
    pub fn aes128(self) -> &'a mut REG::W {
        self.variant(XTS_AES_KEY_LEN::Aes128)
    }
    #[doc = "AES-256 (512-bit XTS key)."]
    #[inline(always)]
    pub fn aes256(self) -> &'a mut REG::W {
        self.variant(XTS_AES_KEY_LEN::Aes256)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:4 - Set each bit to choose efuse key instead of key manager deployed key. Each bit stands for a key type:bit 4 for psram_key; bit 3 for ds_key; bit 2 for hmac_key; bit 1 for flash_key; bit 0 for ecdsa_key"]
    #[inline(always)]
    pub fn use_efuse_key(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - The core clock cycle number to sample one rng input data. Please set it bigger than the clock cycle ratio: T_rng/T_km"]
    #[inline(always)]
    pub fn rnd_switch_cycle(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bit 10 - Set this bit to use software written init key instead of efuse_init_key."]
    #[inline(always)]
    pub fn use_sw_init_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to choose flash crypt using xts-aes-256 or xts-aes-128. 1: use xts-aes-256. 0: use xts-aes-128."]
    #[inline(always)]
    pub fn flash_key_len(&self) -> crate::BitReader<XTS_AES_KEY_LEN> {
        <crate::BitReader<XTS_AES_KEY_LEN>>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to choose psram crypt using xts-aes-256 or xts-aes-128. 1: use xts-aes-256. 0: use xts-aes-128."]
    #[inline(always)]
    pub fn psram_key_len(&self) -> crate::BitReader<XTS_AES_KEY_LEN> {
        <crate::BitReader<XTS_AES_KEY_LEN>>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Set each bit to choose efuse key instead of key manager deployed key. Each bit stands for a key type:bit 4 for psram_key; bit 3 for ds_key; bit 2 for hmac_key; bit 1 for flash_key; bit 0 for ecdsa_key"]
    #[inline(always)]
    pub fn use_efuse_key(&mut self) -> crate::FieldWriter<'_, STATIC_SPEC, 5> {
        <crate::FieldWriter<'_, STATIC_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - The core clock cycle number to sample one rng input data. Please set it bigger than the clock cycle ratio: T_rng/T_km"]
    #[inline(always)]
    pub fn rnd_switch_cycle(&mut self) -> crate::FieldWriter<'_, STATIC_SPEC, 5> {
        <crate::FieldWriter<'_, STATIC_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bit 10 - Set this bit to use software written init key instead of efuse_init_key."]
    #[inline(always)]
    pub fn use_sw_init_key(&mut self) -> crate::BitWriter<'_, STATIC_SPEC> {
        <crate::BitWriter<'_, STATIC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to choose flash crypt using xts-aes-256 or xts-aes-128. 1: use xts-aes-256. 0: use xts-aes-128."]
    #[inline(always)]
    pub fn flash_key_len(&mut self) -> crate::BitWriter<'_, STATIC_SPEC, XTS_AES_KEY_LEN> {
        <crate::BitWriter<'_, STATIC_SPEC, XTS_AES_KEY_LEN>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to choose psram crypt using xts-aes-256 or xts-aes-128. 1: use xts-aes-256. 0: use xts-aes-128."]
    #[inline(always)]
    pub fn psram_key_len(&mut self) -> crate::BitWriter<'_, STATIC_SPEC, XTS_AES_KEY_LEN> {
        <crate::BitWriter<'_, STATIC_SPEC, XTS_AES_KEY_LEN>>::new(self, 12)
    }
}
#[doc = "`STATIC` register"]
pub struct STATIC_SPEC;
unsafe impl crate::RegisterSpec for STATIC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01e0;
}
