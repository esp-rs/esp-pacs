#[doc = "Register `STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Those bits indicates the status of the Manual Encryption block. 0X0 (XTS_AES_IDLE): idle. 0X1 (XTS_AES_BUSY): busy with encryption. 0X2 (XTS_AES_DONE): encryption is completed, but the encrypted result is not accessible to SPI. 0X3 (XTS_AES_AVAILABLE) encrypted result is accessible and available to SPI.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum STATE {
    #[doc = "0: Manual Encryption block is idle."]
    Idle    = 0,
    #[doc = "1: Busy with encryption."]
    Busy    = 1,
    #[doc = "2: Encryption completed, ciphertext not yet accessible to SPI."]
    Done    = 2,
    #[doc = "3: Encrypted result released and accessible to SPI."]
    Release = 3,
}
impl From<STATE> for u8 {
    #[inline(always)]
    fn from(variant: STATE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for STATE {
    type Ux = u8;
}
impl crate::IsEnum for STATE {}
impl crate::FieldReader<STATE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> STATE {
        match self.bits {
            0 => STATE::Idle,
            1 => STATE::Busy,
            2 => STATE::Done,
            3 => STATE::Release,
            _ => unreachable!(),
        }
    }
    #[doc = "Manual Encryption block is idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == STATE::Idle
    }
    #[doc = "Busy with encryption."]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == STATE::Busy
    }
    #[doc = "Encryption completed, ciphertext not yet accessible to SPI."]
    #[inline(always)]
    pub fn is_done(&self) -> bool {
        *self == STATE::Done
    }
    #[doc = "Encrypted result released and accessible to SPI."]
    #[inline(always)]
    pub fn is_release(&self) -> bool {
        *self == STATE::Release
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Those bits indicates the status of the Manual Encryption block. 0X0 (XTS_AES_IDLE): idle. 0X1 (XTS_AES_BUSY): busy with encryption. 0X2 (XTS_AES_DONE): encryption is completed, but the encrypted result is not accessible to SPI. 0X3 (XTS_AES_AVAILABLE) encrypted result is accessible and available to SPI."]
    #[inline(always)]
    pub fn state(&self) -> crate::FieldReader<STATE> {
        <crate::FieldReader<STATE>>::new((self.bits & 3) as u8)
    }
}
#[doc = "`STATE` register"]
pub struct STATE_SPEC;
unsafe impl crate::RegisterSpec for STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
