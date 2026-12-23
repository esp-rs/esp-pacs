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
#[doc = "Set this field to choose the key generator deployment mode. 0: random mode. 1: AES mode. 2: ECDH0 mode. 3: ECDH1 mode. 4: recover mode. 5: export mode. 6-7: reserved.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum KGEN_MODE {
    #[doc = "0: Random key generation mode."]
    Random  = 0,
    #[doc = "1: AES key deployment mode."]
    Aes     = 1,
    #[doc = "2: ECDH0 key exchange mode."]
    Ecdh0   = 2,
    #[doc = "3: ECDH1 key exchange mode."]
    Ecdh1   = 3,
    #[doc = "4: Key recovery mode."]
    Recover = 4,
    #[doc = "5: Key export mode."]
    Export  = 5,
}
impl From<KGEN_MODE> for u8 {
    #[inline(always)]
    fn from(variant: KGEN_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for KGEN_MODE {
    type Ux = u8;
}
impl crate::IsEnum for KGEN_MODE {}
impl crate::FieldReader<KGEN_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<KGEN_MODE> {
        match self.bits {
            0 => Some(KGEN_MODE::Random),
            1 => Some(KGEN_MODE::Aes),
            2 => Some(KGEN_MODE::Ecdh0),
            3 => Some(KGEN_MODE::Ecdh1),
            4 => Some(KGEN_MODE::Recover),
            5 => Some(KGEN_MODE::Export),
            _ => None,
        }
    }
    #[doc = "Random key generation mode."]
    #[inline(always)]
    pub fn is_random(&self) -> bool {
        *self == KGEN_MODE::Random
    }
    #[doc = "AES key deployment mode."]
    #[inline(always)]
    pub fn is_aes(&self) -> bool {
        *self == KGEN_MODE::Aes
    }
    #[doc = "ECDH0 key exchange mode."]
    #[inline(always)]
    pub fn is_ecdh0(&self) -> bool {
        *self == KGEN_MODE::Ecdh0
    }
    #[doc = "ECDH1 key exchange mode."]
    #[inline(always)]
    pub fn is_ecdh1(&self) -> bool {
        *self == KGEN_MODE::Ecdh1
    }
    #[doc = "Key recovery mode."]
    #[inline(always)]
    pub fn is_recover(&self) -> bool {
        *self == KGEN_MODE::Recover
    }
    #[doc = "Key export mode."]
    #[inline(always)]
    pub fn is_export(&self) -> bool {
        *self == KGEN_MODE::Export
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, KGEN_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Random key generation mode."]
    #[inline(always)]
    pub fn random(self) -> &'a mut REG::W {
        self.variant(KGEN_MODE::Random)
    }
    #[doc = "AES key deployment mode."]
    #[inline(always)]
    pub fn aes(self) -> &'a mut REG::W {
        self.variant(KGEN_MODE::Aes)
    }
    #[doc = "ECDH0 key exchange mode."]
    #[inline(always)]
    pub fn ecdh0(self) -> &'a mut REG::W {
        self.variant(KGEN_MODE::Ecdh0)
    }
    #[doc = "ECDH1 key exchange mode."]
    #[inline(always)]
    pub fn ecdh1(self) -> &'a mut REG::W {
        self.variant(KGEN_MODE::Ecdh1)
    }
    #[doc = "Key recovery mode."]
    #[inline(always)]
    pub fn recover(self) -> &'a mut REG::W {
        self.variant(KGEN_MODE::Recover)
    }
    #[doc = "Key export mode."]
    #[inline(always)]
    pub fn export(self) -> &'a mut REG::W {
        self.variant(KGEN_MODE::Export)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Set this field to choose the key generator deployment mode. 0: random mode. 1: AES mode. 2: ECDH0 mode. 3: ECDH1 mode. 4: recover mode. 5: export mode. 6-7: reserved."]
    #[inline(always)]
    pub fn kgen_mode(&self) -> crate::FieldReader<KGEN_MODE> {
        <crate::FieldReader<KGEN_MODE>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:6 - Set this field to choose the key purpose. 1: ecdsa_key_192. 2: ecdsa_key_256. 3: flash_256_1_key. 4: flash_256_2_key. 5: flash_128_key. 6: hmac_key. 7: ds_key. 8: psram_256_1_key. 9: psram_256_2_key. 10: psram_128_key. 11: ecdsa_key_384_l. 12: ecdsa_key_384_h. Others: reserved."]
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
    pub fn kgen_mode(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 3, KGEN_MODE> {
        <crate::FieldWriter<'_, CONF_SPEC, 3, KGEN_MODE>>::new(self, 0)
    }
    #[doc = "Bits 3:6 - Set this field to choose the key purpose. 1: ecdsa_key_192. 2: ecdsa_key_256. 3: flash_256_1_key. 4: flash_256_2_key. 5: flash_128_key. 6: hmac_key. 7: ds_key. 8: psram_256_1_key. 9: psram_256_2_key. 10: psram_128_key. 11: ecdsa_key_384_l. 12: ecdsa_key_384_h. Others: reserved."]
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
