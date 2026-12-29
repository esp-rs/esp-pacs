#[doc = "Register `STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Those bits shows XTS-AES status. 0=IDLE, 1=WORK, 2=RELEASE, 3=USE. IDLE means that XTS-AES is idle. WORK means that XTS-AES is busy with calculation. RELEASE means the encrypted result is generated but not visible to mspi. USE means that the encrypted result is visible to mspi.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum STATE {
    #[doc = "0: Idle (XTS_AES_IDLE)."]
    Idle    = 0,
    #[doc = "1: Busy with encryption (XTS_AES_BUSY)."]
    Busy    = 1,
    #[doc = "2: Encryption completed, result not yet accessible to SPI (XTS_AES_DONE)."]
    Done    = 2,
    #[doc = "3: Encrypted result accessible to SPI (XTS_AES_RELEASE)."]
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
    #[doc = "Idle (XTS_AES_IDLE)."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == STATE::Idle
    }
    #[doc = "Busy with encryption (XTS_AES_BUSY)."]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == STATE::Busy
    }
    #[doc = "Encryption completed, result not yet accessible to SPI (XTS_AES_DONE)."]
    #[inline(always)]
    pub fn is_done(&self) -> bool {
        *self == STATE::Done
    }
    #[doc = "Encrypted result accessible to SPI (XTS_AES_RELEASE)."]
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
    #[doc = "Bits 0:1 - Those bits shows XTS-AES status. 0=IDLE, 1=WORK, 2=RELEASE, 3=USE. IDLE means that XTS-AES is idle. WORK means that XTS-AES is busy with calculation. RELEASE means the encrypted result is generated but not visible to mspi. USE means that the encrypted result is visible to mspi."]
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
