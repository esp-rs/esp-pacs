#[doc = "Register `MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Defines the operation type of the AES Accelerator operating under the Typical AES working mode. & 0x0(AES_EN_128): AES-EN-128 # 0x1(AES_EN_192): AES-EN-192 # 0x2(AES_EN_256): AES-EN-256 # 0x4(AES_DE_128): AES-DE-128 # 0x5(AES_DE_192): AES-DE-192 # 0x6(AES_DE_256): AES-DE-256 &\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MODE {
    #[doc = "0: AES-128 encryption."]
    Encrypt128 = 0,
    #[doc = "1: AES-192 encryption."]
    Encrypt192 = 1,
    #[doc = "2: AES-256 encryption."]
    Encrypt256 = 2,
    #[doc = "4: AES-128 decryption."]
    Decrypt128 = 4,
    #[doc = "5: AES-192 decryption."]
    Decrypt192 = 5,
    #[doc = "6: AES-256 decryption."]
    Decrypt256 = 6,
}
impl From<MODE> for u8 {
    #[inline(always)]
    fn from(variant: MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MODE {
    type Ux = u8;
}
impl crate::IsEnum for MODE {}
impl crate::FieldReader<MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MODE> {
        match self.bits {
            0 => Some(MODE::Encrypt128),
            1 => Some(MODE::Encrypt192),
            2 => Some(MODE::Encrypt256),
            4 => Some(MODE::Decrypt128),
            5 => Some(MODE::Decrypt192),
            6 => Some(MODE::Decrypt256),
            _ => None,
        }
    }
    #[doc = "AES-128 encryption."]
    #[inline(always)]
    pub fn is_encrypt128(&self) -> bool {
        *self == MODE::Encrypt128
    }
    #[doc = "AES-192 encryption."]
    #[inline(always)]
    pub fn is_encrypt192(&self) -> bool {
        *self == MODE::Encrypt192
    }
    #[doc = "AES-256 encryption."]
    #[inline(always)]
    pub fn is_encrypt256(&self) -> bool {
        *self == MODE::Encrypt256
    }
    #[doc = "AES-128 decryption."]
    #[inline(always)]
    pub fn is_decrypt128(&self) -> bool {
        *self == MODE::Decrypt128
    }
    #[doc = "AES-192 decryption."]
    #[inline(always)]
    pub fn is_decrypt192(&self) -> bool {
        *self == MODE::Decrypt192
    }
    #[doc = "AES-256 decryption."]
    #[inline(always)]
    pub fn is_decrypt256(&self) -> bool {
        *self == MODE::Decrypt256
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "AES-128 encryption."]
    #[inline(always)]
    pub fn encrypt128(self) -> &'a mut REG::W {
        self.variant(MODE::Encrypt128)
    }
    #[doc = "AES-192 encryption."]
    #[inline(always)]
    pub fn encrypt192(self) -> &'a mut REG::W {
        self.variant(MODE::Encrypt192)
    }
    #[doc = "AES-256 encryption."]
    #[inline(always)]
    pub fn encrypt256(self) -> &'a mut REG::W {
        self.variant(MODE::Encrypt256)
    }
    #[doc = "AES-128 decryption."]
    #[inline(always)]
    pub fn decrypt128(self) -> &'a mut REG::W {
        self.variant(MODE::Decrypt128)
    }
    #[doc = "AES-192 decryption."]
    #[inline(always)]
    pub fn decrypt192(self) -> &'a mut REG::W {
        self.variant(MODE::Decrypt192)
    }
    #[doc = "AES-256 decryption."]
    #[inline(always)]
    pub fn decrypt256(self) -> &'a mut REG::W {
        self.variant(MODE::Decrypt256)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Defines the operation type of the AES Accelerator operating under the Typical AES working mode. & 0x0(AES_EN_128): AES-EN-128 # 0x1(AES_EN_192): AES-EN-192 # 0x2(AES_EN_256): AES-EN-256 # 0x4(AES_DE_128): AES-DE-128 # 0x5(AES_DE_192): AES-DE-192 # 0x6(AES_DE_256): AES-DE-256 &"]
    #[inline(always)]
    pub fn mode(&self) -> crate::FieldReader<MODE> {
        <crate::FieldReader<MODE>>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Defines the operation type of the AES Accelerator operating under the Typical AES working mode. & 0x0(AES_EN_128): AES-EN-128 # 0x1(AES_EN_192): AES-EN-192 # 0x2(AES_EN_256): AES-EN-256 # 0x4(AES_DE_128): AES-DE-128 # 0x5(AES_DE_192): AES-DE-192 # 0x6(AES_DE_256): AES-DE-256 &"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::FieldWriter<'_, MODE_SPEC, 3, MODE> {
        <crate::FieldWriter<'_, MODE_SPEC, 3, MODE>>::new(self, 0)
    }
}
#[doc = "`MODE` register"]
pub struct MODE_SPEC;
unsafe impl crate::RegisterSpec for MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
