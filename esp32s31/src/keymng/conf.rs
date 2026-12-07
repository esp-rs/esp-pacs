#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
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
    #[doc = "Bits 0:2 - Set this field to choose the key generator deployment mode. 0: random mode. 1: AES mode. 2: ECDH0 mode. 3: ECDH1 mode. 4: recover mode. 5: export mode. 6-7: reserved."]
    #[inline(always)]
    pub fn kgen_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:6 - Set this field to choose the key purpose. 1: ecdsa_key_192. 2: ecdsa_key_256. 3: flash_256_1_key. 4: flash_256_2_key. 5: flash_128_key. 6: hmac_key. 7: ds_key. 8: psram_256_1_key. 9: psram_256_2_key. 10: psram_128_key. 11: ecdsa_key_384_l. 12: ecdsa_key_384_h. 13: aes 14: mspi_lsfr 15: rma_nonce. Others: reserved."]
    #[inline(always)]
    pub fn key_purpose(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Set this field to choose the key generator deployment mode. 0: random mode. 1: AES mode. 2: ECDH0 mode. 3: ECDH1 mode. 4: recover mode. 5: export mode. 6-7: reserved."]
    #[inline(always)]
    pub fn kgen_mode(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 3> {
        <crate::FieldWriter<'_, CONF_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:6 - Set this field to choose the key purpose. 1: ecdsa_key_192. 2: ecdsa_key_256. 3: flash_256_1_key. 4: flash_256_2_key. 5: flash_128_key. 6: hmac_key. 7: ds_key. 8: psram_256_1_key. 9: psram_256_2_key. 10: psram_128_key. 11: ecdsa_key_384_l. 12: ecdsa_key_384_h. 13: aes 14: mspi_lsfr 15: rma_nonce. Others: reserved."]
    #[inline(always)]
    pub fn key_purpose(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 3)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
