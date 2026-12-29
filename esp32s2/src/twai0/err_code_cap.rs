#[doc = "Register `ERR_CODE_CAP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "This register contains information about transmission direction of the node when error occurs. 1: Error occurs when receiving a message; 0: Error occurs when transmitting a message\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ECC_DIRECTION {
    #[doc = "0: Error occurred during transmission."]
    Tx = 0,
    #[doc = "1: Error occurred during reception."]
    Rx = 1,
}
impl From<ECC_DIRECTION> for bool {
    #[inline(always)]
    fn from(variant: ECC_DIRECTION) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<ECC_DIRECTION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ECC_DIRECTION {
        match self.bits {
            false => ECC_DIRECTION::Tx,
            true => ECC_DIRECTION::Rx,
        }
    }
    #[doc = "Error occurred during transmission."]
    #[inline(always)]
    pub fn is_tx(&self) -> bool {
        *self == ECC_DIRECTION::Tx
    }
    #[doc = "Error occurred during reception."]
    #[inline(always)]
    pub fn is_rx(&self) -> bool {
        *self == ECC_DIRECTION::Rx
    }
}
#[doc = "This register contains information about error types: 00: bit error; 01: form error; 10: stuff error; 11: other type of error\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ECC_TYPE {
    #[doc = "0: Bit error."]
    BitError   = 0,
    #[doc = "1: Form error."]
    FormError  = 1,
    #[doc = "2: Stuff error."]
    StuffError = 2,
    #[doc = "3: Other type of error."]
    OtherError = 3,
}
impl From<ECC_TYPE> for u8 {
    #[inline(always)]
    fn from(variant: ECC_TYPE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ECC_TYPE {
    type Ux = u8;
}
impl crate::IsEnum for ECC_TYPE {}
impl crate::FieldReader<ECC_TYPE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ECC_TYPE {
        match self.bits {
            0 => ECC_TYPE::BitError,
            1 => ECC_TYPE::FormError,
            2 => ECC_TYPE::StuffError,
            3 => ECC_TYPE::OtherError,
            _ => unreachable!(),
        }
    }
    #[doc = "Bit error."]
    #[inline(always)]
    pub fn is_bit_error(&self) -> bool {
        *self == ECC_TYPE::BitError
    }
    #[doc = "Form error."]
    #[inline(always)]
    pub fn is_form_error(&self) -> bool {
        *self == ECC_TYPE::FormError
    }
    #[doc = "Stuff error."]
    #[inline(always)]
    pub fn is_stuff_error(&self) -> bool {
        *self == ECC_TYPE::StuffError
    }
    #[doc = "Other type of error."]
    #[inline(always)]
    pub fn is_other_error(&self) -> bool {
        *self == ECC_TYPE::OtherError
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:4 - This register contains information about the location of errors, see Table 181 for details."]
    #[inline(always)]
    pub fn ecc_segment(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - This register contains information about transmission direction of the node when error occurs. 1: Error occurs when receiving a message; 0: Error occurs when transmitting a message"]
    #[inline(always)]
    pub fn ecc_direction(&self) -> crate::BitReader<ECC_DIRECTION> {
        <crate::BitReader<ECC_DIRECTION>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - This register contains information about error types: 00: bit error; 01: form error; 10: stuff error; 11: other type of error"]
    #[inline(always)]
    pub fn ecc_type(&self) -> crate::FieldReader<ECC_TYPE> {
        <crate::FieldReader<ECC_TYPE>>::new(((self.bits >> 6) & 3) as u8)
    }
}
#[doc = "`ERR_CODE_CAP` register"]
pub struct ERR_CODE_CAP_SPEC;
unsafe impl crate::RegisterSpec for ERR_CODE_CAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
