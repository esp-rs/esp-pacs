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
    pub fn flash_key_len(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to choose psram crypt using xts-aes-256 or xts-aes-128. 1: use xts-aes-256. 0: use xts-aes-128."]
    #[inline(always)]
    pub fn psram_key_len(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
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
    pub fn flash_key_len(&mut self) -> crate::BitWriter<'_, STATIC_SPEC> {
        <crate::BitWriter<'_, STATIC_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to choose psram crypt using xts-aes-256 or xts-aes-128. 1: use xts-aes-256. 0: use xts-aes-128."]
    #[inline(always)]
    pub fn psram_key_len(&mut self) -> crate::BitWriter<'_, STATIC_SPEC> {
        <crate::BitWriter<'_, STATIC_SPEC>>::new(self, 12)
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
